#!/usr/bin/env bash
# flags-repro.sh [OUT_DIR]: builds and runs flags-repro.c against CORE-MATH's binary16 exp, log, sin and rsqrt with the oracle's
# flags for the flag regressions (docs/plan_context/binary16.md). Re-executes itself in the
# development shell. CORE_MATH_SRC is the pinned CORE-MATH source.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
if [[ -z ${IN_NIX_SHELL:-} ]]; then exec nix develop "$here/../.." -c bash "$0" "$@"; fi
cm=${CORE_MATH_SRC:?run in the project Nix development shell}
if [[ -z ${1:-} ]]; then mkdir -p "$here/../../.evidence/binary16"; fi
w=${1:-$(mktemp -d "$here/../../.evidence/binary16/run.XXXXXXXX")}; mkdir -p "$w"
f=(-O2 -ffp-contract=off -fno-fast-math -frounding-math -mfma)
for p in "expf16 exp" "logf16 log" "sinf16 sin" "rsqrtf16 rsqrt"; do set -- $p; cc "${f[@]}" -I"$cm/src/binary16/$2" -c "$cm/src/binary16/$2/$1.c" -o "$w/$1.o"; done
cc "${f[@]}" "$here/flags-repro.c" "$w/expf16.o" "$w/logf16.o" "$w/sinf16.o" "$w/rsqrtf16.o" -lm -o "$w/flags-repro"
"$w/flags-repro"
