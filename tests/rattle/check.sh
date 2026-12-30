#!/usr/bin/env bash
# Cheap checks for ./test. Rebuilding the research compiler and checking
# the AnTT proof is a separate experiment (verdict.sh).
set -euo pipefail
pilot=$(dirname "$0")
rust=$1 sinpi=$2 cospi=$3
rt=$pilot/quadrant/src/main.rt

# Only the postconditions and the position of the opening brace differ.
# A precondition, a second definition or a change of types must fail too.
sed -n '/^fn indices(/,/^}/p' "$rust" > rust.fn
sed -n '/^fn indices(/,/^}/p' "$rt" |
    sed '/^fn indices(/,/^{$/{ /^    ensures /d; }' |
    sed '/^fn indices(/{N;s/\n{$/ {/;}' > rattle.fn
[[ $(grep -c '^fn indices(' rust.fn) == 1 ]]
diff -u rust.fn rattle.fn
[[ $(grep -Fc 'let (is, ic, jm, ss, sc) = indices(s as u32);' "$rust") == 2 ]]
for file in "$sinpi" "$cospi"; do
    grep -Fq 'let ax = ix & (!0u64 >> 1);' "$file"
    grep -Fq 'let e = (ax >> 52) as i32;' "$file"
    grep -Fq '= ax.wrapping_sub(((e - 1) as u64) << 52);' "$file"
    grep -Fq 'if ax == f64::INFINITY.to_bits() {' "$file"
done
echo 'The Rust and Rattle indices functions agree in source.'

# Independent bit-vector models of the old and new integer expressions.
# Refute one broken replacement per model, using both pinned solvers.
check() {
    local name=$1 mutation=$2 solver
    sed "$mutation" "$pilot/$name.smt2" > "bad-$name.smt2"
    for solver in bitwuzla cvc5; do
        "$solver" "$pilot/$name.smt2" > answer
        [[ $(cat answer) == unsat ]]
        "$solver" "bad-$name.smt2" > answer
        [[ $(cat answer) == sat ]]
        echo "$solver: $name equivalent, control refuted"
    done
}
check indices 's/(bvsub (_ bv2048 32) t)/(bvsub (_ bv2047 32) t)/'
check significand 's/(bvsub e #x00000001)/(bvsub e #x00000000)/'
