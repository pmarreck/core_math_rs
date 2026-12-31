#!/usr/bin/env bash
# asm.sh [OUT_DIR]: the machine code of the plain binary16 functions (expf16, logf16, sinf16 and what they call that is
# not inlined) against CORE-MATH's C, for size: the library with the f16 feature at x86-64-v3 (opt-level 3, fat LTO, one
# codegen unit, as the benchmark builds it) and the C built as the benchmark builds it (-O3 -march=x86-64-v3
# -ffp-contract=off -fno-fast-math), instructions of each function. Re-executes itself in the development shell. At nice 19.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tree=$here/../..
if [[ -z ${IN_NIX_SHELL:-} ]]; then exec nix develop "$tree" -c bash "$0" "$@"; fi
core_math=${CORE_MATH_SRC:?run in the project Nix development shell}
mkdir -p "$here/../../.evidence/binary16"
out=${1:-$(mktemp -d "$here/../../.evidence/binary16/run.XXXXXXXX")}
mkdir -p "$out"
(cd "$tree" && CARGO_TARGET_DIR=$out/target RUSTFLAGS="-C target-cpu=x86-64-v3" \
    CARGO_PROFILE_RELEASE_OPT_LEVEL=3 CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
    nice -n 19 ionice -c 3 cargo rustc -j 8 --offline --frozen --release --lib --features f16 -- --emit asm) >"$out/build.log" 2>&1 || { cat "$out/build.log"; exit 1; }
rs=$(find "$out/target" -name '*.s' -printf '%T@ %p\n' | sort -n | tail -1 | cut -d' ' -f2-)
echo "rust asm: $rs"
# The instructions of each function of the Rust asm that mentions a binary16 function, other than the directed modes'.
count() { awk -v s="$2:" '$0 == s { on = 1; next } on && /^\.Lfunc_end/ { exit } on && /^\t[a-z]/ && !/^\t\.(cfi|p2align|type|size|globl|section)/ { n++ } END { print n + 0 }' "$1"; }
for symbol in $(grep -E '^_R[A-Za-z0-9_]*(expf16|logf16|sinf16)[A-Za-z0-9_]*:$' "$rs" | tr -d ':' | sort -u); do
    case $symbol in *upward* | *downward* | *toward_zero* | *status*) continue ;; esac
    printf 'rust %s: %s instructions\n' "$(sed -E 's/Cs[A-Za-z0-9]+_//; s/_RNvNt12core_math_rs//; s/_RINv(Nt)?(Nt)?12core_math_rs//' <<<"$symbol")" "$(count "$rs" "$symbol")"
done | sort | tee "$out/rust.txt"
for pair in "expf16 exp" "logf16 log" "sinf16 sin"; do
    set -- $pair
    cc -O3 -march=x86-64-v3 -ffp-contract=off -fno-fast-math -S -I"$core_math/src/binary16/$2" "$core_math/src/binary16/$2/$1.c" -o "$out/c-$1.s"
    awk '
        /^[a-zA-Z_][A-Za-z0-9_.]*:$/ { name = substr($0, 1, length($0) - 1); n[name] = 0; cur = name; next }
        /^\t[a-z]/ && !/^\t\.(cfi|p2align|type|size|globl|section|file|text|ident|string|long|quad|zero|align)/ && cur != "" { n[cur]++ }
        END { for (k in n) if (k !~ /^\.L/ && n[k] > 0) printf "c %s: %d instructions\n", k, n[k] }
    ' "$out/c-$1.s"
done | sort | tee "$out/c.txt"
for pair in "expf16 exp" "logf16 log" "sinf16 sin"; do
    set -- $pair
    cc -O3 -march=x86-64-v3 -ffp-contract=off -fno-fast-math -c -I"$core_math/src/binary16/$2" "$core_math/src/binary16/$2/$1.c" -o "$out/c-$1.o"
    echo "c $1: text bytes $(size "$out/c-$1.o" | awk 'NR == 2 { print $1 }') (text and data, the tables: $(size "$out/c-$1.o" | awk 'NR == 2 { print $1 + $2 }'))"
done | tee "$out/c-bytes.txt"
