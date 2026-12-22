#!/usr/bin/env bash
# The controls of the exhaustive campaign (tools/exhaustive32/run.sh): each makes the port, or the
# C's digest program, wrong in one way, and the digest line of a chunk of 2^24 inputs that reaches the
# change must then differ from the other side's (or, for the NaN rule, report a violation). A campaign
# that would not see a wrong rounding, a wrong flag, a wrong NaN, or a digest that ignores the flags,
# would be no evidence.
#
# Usage: tools/exhaustive32/control.sh OUT_DIR   (at nice 19; OUT_DIR holds the copies and their builds)
set -uo pipefail
tree=$(cd -- "$(dirname -- "$0")/../.." && pwd)
if [[ -z ${IN_NIX_SHELL:-} ]]; then exec nix develop "$tree" -c "$0" "$@"; fi
core_math=${CORE_MATH_SRC:?run in the project Nix development shell}
out=$(mkdir -p "${1:?usage: control.sh OUT_DIR}" && cd -- "$1" && pwd) || exit 1
die() { printf 'exhaustive32 control: %s\n' "$*" >&2; exit 1; }
low() { nice -n 19 ionice -c 3 "$@"; }

# The oracles, as the check builds them (sourcing oracle-build.sh).
work=$out/oracles
if [[ ! -x $work/oracle32/oracle32 ]]; then
    [[ ! -e $work ]] || die "$work is incomplete; move it aside"
    mkdir -p "$work"
    (set -e; cd "$tree"; source tests/core-math/oracle-build.sh) >"$out/oracle-build.log" 2>&1 || die 'the oracles did not build'
fi
cflags=(-O2 -ffp-contract=off -fno-fast-math -frounding-math -mfma -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3)

# fields LINE: the line of a digest without its trailing `rule=`: what the C prints too.
fields() { cut -d' ' -f1-7 <<<"$1"; }

# port_control NAME FUNCTION MODE CHUNK FILE OLD NEW: FILE of a copy of the tree has OLD once; with NEW
# the port's line for the chunk differs from the C's.
port_control() {
    local name=$1 f=$2 mode=$3 chunk=$4 file=$5 old=$6 new=$7 dir=$out/control-$1
    dir=$(mktemp -d "$dir.XXXXXXXX") || die "cannot allocate control directory"
    cp -r --no-preserve=mode "$tree"/{Cargo.toml,Cargo.lock,examples,src,tests} "$dir/" || die "cannot copy control inputs"
    [[ $(grep -cF -- "$old" "$dir/$file") == 1 ]] || die "control $name: '$old' is not exactly once in $file"
    OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' "$dir/$file" >"$dir/$file.new" &&
        mv "$dir/$file.new" "$dir/$file" || die "could not mutate $file"
    (cd "$dir" && RUSTFLAGS='-C overflow-checks=on -C target-feature=+fma' CARGO_TARGET_DIR=$out/target-control low cargo build -j 8 --offline --frozen --release --example exhaustive32) >"$dir/build.log" 2>&1 ||
        { cat "$dir/build.log" >&2; die "control $name: the mutated port did not build"; }
    local c port
    c=$(low "$work/oracle32/oracle32" digest "$mode" "$f" "$chunk" "$chunk")
    port=$(low "$out/target-control/release/examples/exhaustive32" digest "$mode" "$f" "$chunk" "$chunk")
    if [[ $(fields "$c") != "$(fields "$port")" || $port != *' rule=0' ]]; then
        printf 'control %s fails as it should:\n  C:    %s\n  port: %s\n' "$name" "$c" "$port"
    else
        die "control $name: the campaign did not see the change: $port"
    fi
}

# c_control NAME FUNCTION MODE CHUNK OLD NEW: oracle32.c of a copy has OLD once; with NEW the C's line
# for the chunk differs from the unchanged port's.
c_control() {
    local name=$1 f=$2 mode=$3 chunk=$4 old=$5 new=$6 dir=$out/control-$1
    dir=$(mktemp -d "$dir.XXXXXXXX") || die "cannot allocate control directory"
    cp "$tree/tests/oracle32/oracle32.c" "$dir/oracle32.c"
    [[ $(grep -cF -- "$old" "$dir/oracle32.c") == 1 ]] || die "control $name: '$old' is not exactly once in oracle32.c"
    OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' "$dir/oracle32.c" >"$dir/changed.c"
    cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/oracle32" -o "$dir/oracle32" "$dir/changed.c" "$work"/oracle32/*.o -lm || die "control $name: the changed C did not build"
    local c port
    c=$(low "$dir/oracle32" digest "$mode" "$f" "$chunk" "$chunk")
    port=$(low "$out/clean-port" digest "$mode" "$f" "$chunk" "$chunk" 2>/dev/null || true)
    [[ -n $port ]] || die "control $name: no clean port"
    if [[ $(fields "$c") != "$(fields "$port")" ]]; then
        printf 'control %s fails as it should:\n  C:    %s\n  port: %s\n' "$name" "$c" "$port"
    else
        die "control $name: the campaign did not see the change: $c"
    fi
}

# The unchanged port, for the controls of the C.
(cd "$tree" && RUSTFLAGS='-C overflow-checks=on -C target-feature=+fma' CARGO_TARGET_DIR=$out/target-clean low cargo build -j 8 --offline --frozen --release --example exhaustive32) >"$out/build-clean.log" 2>&1 ||
    die 'the port did not build'
cp "$out/target-clean/release/examples/exhaustive32" "$out/clean-port"
# And the C and the port agree on the chunks the controls use (else a difference would mean nothing).
for spec in "expf upward 0" "expf nearest 3" "sinf nearest 63" "expf nearest 127"; do
    read -r f mode chunk <<<"$spec"
    c=$(low "$work/oracle32/oracle32" digest "$mode" "$f" "$chunk" "$chunk")
    port=$(low "$out/clean-port" digest "$mode" "$f" "$chunk" "$chunk")
    [[ $(fields "$c") == "$(fields "$port")" && $port == *' rule=0' ]] || die "the unchanged port differs from the C on $spec"
done
echo 'the unchanged port equals the C on the chunks of the controls'

# The conversion to float moving the wrong way, to nearest-ties-away or not at all.
port_control to-f32-upward-wrong-way expf upward 63 src/rounding/single.rs 'RoundingMode::Upward => m < d,' 'RoundingMode::Upward => m > d,'
# The tiny arguments' sum as the plain one (chunk 0: |x| < 2^-16).
port_control expf-tiny-plain-sum expf upward 0 src/expf/mod.rs 'to_f32::<R>(round_sum::<R>(1.0, round_product::<R>(z, inner)))' 'to_f32::<R>(1.0 + z * inner)'
# A flag decision: inexact dropped for tiny arguments.
port_control expf-inexact-tiny expf nearest 0 src/expf/status.rs 'if aix == 0x7f80_0000 || aix == 0 {' 'if aix == 0x7f80_0000 || aix <= 0x3300_0000 {'
# An exception flag: the overflow threshold one float up (chunk 0x42 holds it).
port_control expf-overflow-threshold expf nearest 66 src/expf/status.rs 'if ix > 0x42b1_7217 && ix >> 31 == 0 {' 'if ix > 0x42b1_7218 && ix >> 31 == 0 {'
# The NaN rule: a NaN argument returned as the default NaN (chunk 0x7f has the NaNs).
port_control expf-nan-argument expf nearest 127 src/expf/mod.rs 'return quieted32(x);' 'return f32::NAN;'
# A hard case of sinf's table: the high part one ulp up (0x3f3adc51 is in chunk 0x3f).
port_control sinf-database-high-part sinf nearest 63 src/sinf/mod.rs 'f32::from_bits(0x3f2ab445),' 'f32::from_bits(0x3f2ab446),'
# The C's digest program ignoring the flags, or the results of NaNs.
c_control c-digest-without-flags expf nearest 66 'h = (h ^ ((uint64_t)r << 8 | flags)) * FNV_PRIME;' 'h = (h ^ ((uint64_t)r << 8)) * FNV_PRIME;'
c_control c-flags-not-read expf upward 0 'int f = fetestexcept(FE_ALL_EXCEPT);' 'int f = 0;'
printf 'exhaustive32 controls: all fail as they should\n'
