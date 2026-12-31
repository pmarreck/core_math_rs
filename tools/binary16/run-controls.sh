#!/usr/bin/env bash
# tools/binary16/run-controls.sh FUNCTION...: the lanes of tests/core-math/lib.sh on the binary16 controls of FUNCTION...
# (tests/core-math/functions16/FUNCTION.sh; `helpers` for controls_binary16_helpers), as
# a runner for the binary16 ones: it sets up what check.sh would (die, work, out,
# the crate copy, the oracles), sources lib.sh (its own controls run), declares the controls and runs them in
# CONTROL_LANES lanes (default 16). Build fresh oracles unless ORACLES
# explicitly names a build. TREE defaults to the checkout.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
v=$(cd "${TREE:-$here/../..}" && pwd)
if [[ -z ${IN_NIX_SHELL:-} ]]; then exec nix develop "$v" -c nice -n 19 ionice -c 3 bash "$0" "$@"; fi
core_math=${CORE_MATH_SRC:?run in the project Nix development shell}
die() { printf 'core_math_rs check failed: %s\n' "$*" >&2; exit 1; }
(($#)) || die 'name a function or helpers'
mkdir -p "$v/.evidence/binary16"
base=$(mktemp -d "$v/.evidence/binary16/controls.XXXXXXXX")
work=$base/work out=$base/out
mkdir -p "$work" "$out/controls"
mkdir "$work/crate"
cp -r --no-preserve=mode "$v"/{Cargo.toml,Cargo.lock,examples,src,tests} "$work/crate/"
cd "$work/crate"
if [[ -n ${ORACLES:-} ]]; then
    export CORE_MATH_ORACLE16=$ORACLES/oracle16/oracle16
    while read -r f _; do export "CORE_MATH_ADJUDICATOR_${f^^}=$ORACLES/mpfr/$f"; done < tests/oracle16/functions.txt
else
    source tests/core-math/oracle-build.sh
fi
source tests/core-math/lib.sh
source tests/core-math/controls16.sh
control_lanes=${CONTROL_LANES:-16}
[[ $control_lanes =~ ^[1-9][0-9]*$ ]] || die 'CONTROL_LANES must be positive'
control_number=0
for f in "$@"; do if [[ $f == helpers ]]; then controls_binary16_helpers; else source "tests/core-math/functions16/$f.sh"; "controls_$f"; fi; done
printf 'controls: %s declared, run in %s lanes\n' "${#control_queue[@]}" "$control_lanes"
((${#control_queue[@]})) || die 'no controls selected'
run_controls "$work/control-jobs" "$control_lanes" || die 'a control did not fail as it should (above)'
unstable=$(unstable_lines "$out")
[[ -z $unstable ]] || die "unstable lines: $unstable"
echo "base: $base"
