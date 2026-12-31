#!/usr/bin/env bash
# tools/binary16/check.sh [TREE] [STEP...]: the focused checks of the binary16 functions (TREE defaults to the repository): the oracles and MPFR programs
# built from TREE as tests/core-math/oracle-build.sh builds them (sourced, never copied), then
#   fmt            cargo fmt --check
#   clippy         cargo clippy --all-targets -- -D warnings, without and with the f16 feature
#   unit           the unit tests without the feature, with it and with the hardware fma and libm::fma
#   oracle16       the binary16 oracle and the tables of flags, with the hardware fma and with libm::fma
#                  (digests compared)
#   oracle32       the binary32 oracle (a layer must not change it)
# Logs and fresh oracles live in TREE/.evidence/binary16. Default: all steps.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); t=$(cd "${1:-$here/../..}" && pwd); (($#)) && shift
if [[ -z ${IN_NIX_SHELL:-} ]]; then exec nix develop "$t" -c bash "$0" "$t" "$@"; fi
core_math=${CORE_MATH_SRC:?run in the project Nix development shell}
steps=("$@"); ((${#steps[@]})) || steps=(fmt clippy unit oracle16 oracle32)
want() { local s; for s in "${steps[@]}"; do [[ $s == "$1" ]] && return 0; done; return 1; }
for requested in "${steps[@]}"; do
    case $requested in fmt|clippy|unit|oracle16|oracle32) ;; *) echo "unknown step: $requested" >&2; exit 2 ;; esac
done
cd "$t"
mkdir -p .evidence/binary16
out=$(mktemp -d "$t/.evidence/binary16/check.XXXXXXXX")
echo "logs in $out"
if want unit || want oracle16 || want oracle32; then
    # Rebuild from the current pin and registries. A previous run can
    # contain a different set of functions or an older C implementation.
    work=$out/oracles
    mkdir "$work"
    source tests/core-math/oracle-build.sh
fi
step() { local name=$1 s; shift; echo "== $name $(date +%T)"; nice -n 19 ionice -c 3 "$@" >"$out/$name.log" 2>&1; s=$?; echo "   exit=$s $(date +%T)"; return "$s"; }
fma=(env RUSTFLAGS="-C overflow-checks=on -C target-feature=+fma" CARGO_TARGET_DIR=$t/.evidence/binary16/target-fma)
libm=(env RUSTFLAGS="-C overflow-checks=on" CARGO_TARGET_DIR=$t/.evidence/binary16/target-libm)
if want fmt; then step fmt cargo fmt --check || exit 1; fi
if want clippy; then
    step clippy env CARGO_TARGET_DIR=$t/.evidence/binary16/target-clippy cargo clippy -j 8 --offline --frozen --all-targets -- -D warnings || exit 1
    step clippy-f16 env CARGO_TARGET_DIR=$t/.evidence/binary16/target-clippy cargo clippy -j 8 --offline --frozen --all-targets --features f16 -- -D warnings || exit 1
fi
if want unit; then
    step unit-fma "${fma[@]}" cargo test -j 8 --offline --frozen --release --lib || exit 1
    step unit-libm "${libm[@]}" cargo test -j 8 --offline --frozen --release --lib || exit 1
    step unit-f16-fma "${fma[@]}" cargo test -j 8 --offline --frozen --release --features f16 --lib || exit 1
    step unit-f16-libm "${libm[@]}" cargo test -j 8 --offline --frozen --release --features f16 --lib || exit 1
fi
if want oracle16; then
    step oracle16-fma "${fma[@]}" cargo test -j 8 --offline --frozen --release --features f16 --test oracle16 -- --show-output --test-threads=16 || exit 1
    step oracle16-libm "${libm[@]}" cargo test -j 8 --offline --frozen --release --features f16 --test oracle16 -- --show-output --test-threads=16 || exit 1
    step status-tables16-libm "${libm[@]}" cargo test -j 8 --offline --frozen --release --features f16 --test status_tables16 -- --show-output || exit 1
    step status-tables16-fma "${fma[@]}" cargo test -j 8 --offline --frozen --release --features f16 --test status_tables16 -- --show-output || exit 1
    if [[ -s tests/oracle16/functions.txt ]]; then
        for build in fma libm; do
            grep "^oracle16-" "$out/oracle16-$build.log" | sed "s/ hardware_fma=[a-z]*//" | LC_ALL=C sort > "$out/$build.digests" || exit 1
        done
        diff "$out/fma.digests" "$out/libm.digests" || { echo "DIGESTS DIFFER between fma and libm" >&2; exit 1; }
        echo "digests: fma and libm equal"
    fi
fi
if want oracle32; then
    step oracle32-fma "${fma[@]}" cargo test -j 8 --offline --frozen --release --test oracle32 -- --show-output --test-threads=16 || exit 1
    step status-tables32 "${fma[@]}" cargo test -j 8 --offline --frozen --release --test status_tables32 -- --show-output || exit 1
fi
if want unit || want oracle16 || want oracle32; then
    find "$out" -maxdepth 1 -name '*.log' -exec grep -h '^test result\|^test .* FAILED' {} + | sort | uniq -c
fi
echo "done $(date +%T)"
