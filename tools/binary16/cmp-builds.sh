#!/usr/bin/env bash
# cmp-builds.sh [OUT_DIR]: CORE-MATH's binary16 functions built two ways, run on every input in each rounding
# mode, results (NaN bits included) and the five flags compared: A with the oracle's flags (tests/core-math/oracle-build.sh:
# -mfma, which converts float to _Float16 with libgcc's __truncsfhf2) and B with -march=x86-64-v3 (vcvtps2ph, which
# rounds as MXCSR says). Run inside the development shell (it re-executes itself in it). CORE_MATH_SRC is the pinned
# CORE-MATH source (the directory holding src/binary16).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
if [[ -z ${IN_NIX_SHELL:-} ]]; then exec nix develop "$here/../.." -c bash "$0" "$@"; fi
cm=${CORE_MATH_SRC:?run in the project Nix development shell}
if [[ -n ${1:-} ]]; then
    w=$1
    mkdir -p "$w"
else
    mkdir -p "$here/../../.evidence/binary16"
    w=$(mktemp -d "$here/../../.evidence/binary16/run.XXXXXXXX")
fi
base=(-O2 -ffp-contract=off -fno-fast-math -frounding-math -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3)
objects=()
: > "$w/functions.h"
while read -r name dir; do
  set -- "$name" "$dir"
  printf 'D(%s)\n' "$name" >> "$w/functions.h"
  objects+=("$w/$name.A.o" "$w/$name.B.o")
  cc "${base[@]}" -mfma -Dcr_$1=cr_$1_A -D$1=$1_A -I"$cm/src/binary16/$2" -c "$cm/src/binary16/$2/$1.c" -o "$w/$1.A.o"
  cc "${base[@]}" -march=x86-64-v3 -Dcr_$1=cr_$1_B -D$1=$1_B -I"$cm/src/binary16/$2" -c "$cm/src/binary16/$2/$1.c" -o "$w/$1.B.o"
done < "$here/../../tests/oracle16/functions.txt"
((${#objects[@]} > 0))
cc "${base[@]}" -mfma -I"$w" -o "$w/cmp-builds" "$here/cmp-builds.c" "${objects[@]}" -lm
"$w/cmp-builds"
