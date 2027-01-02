#!/usr/bin/env bash
# Inputs are read-only store paths. All writes stay in the build directory.
set -euo pipefail
library=$1 proofs=$2 scripts=$3
# Create both mutation directories before copying the read-only source.
mkdir -p "$out" crate/src/{rounding,sinpi}
cp "$library"/Cargo.{toml,lock} crate/
cp -r "$library/src/." crate/src/
# Write fresh files rather than modifying the Rust sources in place.
cat "$library/src/lib.rs" "$scripts/wrappers.rs" > lib.rs
echo "pub use rounding::{decoded_m, decoded_q, decoded_negative};" >> lib.rs
mv lib.rs crate/src/lib.rs
cat "$library/src/rounding/exact_fma.rs" "$scripts/decode.rs" > exact.rs
mv exact.rs crate/src/rounding/exact_fma.rs
# round_scaled is reexported only for unit tests. Add the same visibility
# to this isolated build, leaving the helper and its cfg settings intact.
expose_scale() {
    cat "$1" > exposed.rs
    echo 'pub(crate) use decide::decide_exact as proof_decide_exact;' >> exposed.rs
    echo 'pub(crate) use scale::round_scaled as proof_scaled;' >> exposed.rs
    echo 'pub use exact_fma::{decoded_m, decoded_q, decoded_negative};' >> exposed.rs
    mv exposed.rs crate/src/rounding.rs
}
expose_scale "$library/src/rounding.rs"
rustc --edition 2024 -O "$scripts/tiny.rs" -o tiny
build() {
    (cd crate && RUSTFLAGS="-C target-cpu=x86-64-v3" cargo rustc --offline --frozen \
        --target x86_64-unknown-linux-musl --release --lib -- \
        --emit=llvm-ir="$PWD/../$1.ll" -Ccodegen-units=1)
}
translate() { luajit "$scripts/translate.lua" "$@"; }
expect() {
    local solver=$1 file=$2 want=$3 count=$4 answers
    shift 4
    answers=$(mktemp)
    "$solver" "$@" "$file" > "$answers"
    awk -v want="$want" -v n="$count" '
        $0!=want {print FILENAME, NR, $0 > "/dev/stderr"; exit 1}
        END {if (NR!=n) exit 1}' "$answers" || {
        rm -f "$answers"
        echo "$solver: $file expected $count $want answers" >&2
        exit 1
    }
    rm -f "$answers"
}
# The quadrant contract proves the table bounds. Independently check that
# the pinned optimizer eliminates the direct panic calls on all eight paths.
# Match the module and function suffix without depending on the crate hash.
check_quadrant() {
    awk -v broken="$2" '
        BEGIN {
            for (i = 0; i < 2; i++) {
                f = i ? "sinpi" : "cospi"
                prefix = "12core_math_rs5" f
                wanted[prefix "5" f] = 1
                wanted[prefix "12" f "_upward"] = 1
                wanted[prefix "14" f "_downward"] = 1
                wanted[prefix "17" f "_toward_zero"] = 1
            }
        }
        /^define / {
            name = $0
            sub(/\(.*/, "", name)
            sub(/^.*12core_math_rs5/, "12core_math_rs5", name)
            active = (name in wanted)
        }
        active && /panic_bounds_check\(/ { calls[name]++ }
        active && /^}/ { seen[name]++; active = 0 }
        END {
            for (name in wanted)
                if (seen[name] != 1 || (calls[name] > 0) != broken) {
                    print name, "definitions", seen[name]+0, "bounds calls", calls[name]+0 > "/dev/stderr"
                    failed = 1
                }
            exit failed
        }' "$1"
}
build original
check_quadrant original.ll 0
# An omitted function is never evidence that its bounds checks vanished.
if check_quadrant /dev/null 0 2>missing-quadrant; then exit 1; fi
[[ $(grep -c ' definitions 0 bounds calls 0$' missing-quadrant) == 8 ]]
# Refuse to silently omit a new lemma or vector family.
grep -Fx 'pub(crate) const EPS: f64 = b(0x3c0fd00000000000);' "$library/src/exp2/mod.rs"
grep -Fx 'pub(crate) const PAIR_EPS: f64 = b(0x3c10000000000000);' "$library/src/exp2/mod.rs"
families=(sum:round_sum product:round_product pair:round_pair pair_scaled:round_pair_scaled
          pair_scaled_fast:round_pair_scaled_fast decide:decide_exact
          test:scaled_test scale:round_scaled div:round_div far:hypot_far tiny:sincos_tiny
          cube:cbrt_biased root:rsqrt_biased eps:exp2_eps fast:exp2_fast)
for pair in "${families[@]}"; do
    family=${pair#*:}
    echo "$family.txt" >> vectors.list
    printf '%s\n' "${family}_"{upward,downward,towardzero}.smt2 >> lemmas.list
done
printf '%s\n' step_f64.txt step_f32.txt round_sum_step.txt round_product_step.txt >> vectors.list
# round_div_cuts is an integer lemma with no additional LLVM wrapper or vectors.
printf '%s\n' exact_fma_{value,decoded_product}.smt2 round_div_{range,cuts}.smt2 \
    round_div_{cell,special}_{upward,downward,towardzero}.smt2 \
    round_pair_scaled_fast_guard.smt2 \
    decide_tail_{exact,bounded}.smt2 decide_inside_{upward,downward,towardzero}.smt2 \
    step_f64.smt2 step_f32.smt2 \
    round_sum_step_{upward,downward,towardzero}.smt2 \
    round_product_step_{upward,downward,towardzero}.smt2 >> lemmas.list
diff -u <(sort vectors.list) <(cd "$proofs/vectors" && printf '%s\n' *.txt | sort)
diff -u <(sort lemmas.list) <(cd "$proofs" && printf '%s\n' *.smt2 | sort)
for name in step_f64 step_f32; do
    translate original.ll "$name" property "$proofs/$name.smt2" > "$out/$name.smt2"
    translate original.ll "$name" equivalence "$proofs/$name.smt2" > "$out/$name.equiv.smt2"
    for q in "$out/$name.smt2" "$out/$name.equiv.smt2"; do
        cvc5 --fp-exp --parse-only "$q"
        bitwuzla --parse-only "$q"
        for solver in bitwuzla cvc5; do expect "$solver" "$q" unsat 1; done
    done
    vectors=$proofs/vectors/$name.txt
    count=$(awk '$1=="any"{n++} END{print n+0}' "$vectors")
    ((count > 0))
    translate original.ll "$name" z3-vectors "$vectors" > "$name.z3.smt2"
    expect z3 "$name.z3.smt2" unsat "$count"
    translate original.ll "$name" vectors "$vectors" > "$name.bw.smt2"
    expect bitwuzla "$name.bw.smt2" unsat "$count"
    echo "$name: property, equivalence (2 solvers) and $count vectors checked" | tee -a "$out/summary.txt"
done
for key in exact_fma_value exact_fma_decoded_product; do
    for query in property equivalence; do
        translate original.ll "$key" "$query" "$proofs/$key.smt2" > "$out/$key.$query.smt2"
        cvc5 --fp-exp --parse-only "$out/$key.$query.smt2"
    done
    for solver in bitwuzla z3; do expect "$solver" "$out/$key.equivalence.smt2" unsat 1; done
    expect cvc5 "$out/$key.equivalence.smt2" unsat 1 --fp-exp
    echo "$key: all decoder fields equivalent in three solvers" | tee -a "$out/summary.txt"
done
check_family() {
    local pair=$1 mode name q op family vectors count model solver
    op=${pair%:*} family=${pair#*:}
    vectors=$proofs/vectors/$family.txt
    for mode in upward downward towardzero; do
        name=${op}_$mode
        model=$proofs/${family}_$mode.smt2
        translate original.ll "$name" property "$model" > "$out/$name.smt2"
        translate original.ll "$name" equivalence "$proofs/${family}_$mode.smt2" > "$out/$name.equiv.smt2"
        if [[ $op == div ]]; then
            translate original.ll "$name" special "$proofs/round_div_special_$mode.smt2" > "$out/$name.special.smt2"
            translate original.ll "$name" range "$model" > "$out/$name.range.smt2"
            translate original.ll "$name" chain "$model" > "$out/$name.chain.smt2"
        elif [[ $op == scale ]]; then
            translate original.ll "$name" cell "$proofs/round_div_cell_$mode.smt2" > "$out/$name.cell.smt2"
        fi
        for q in "$out/$name".*.smt2 "$out/$name.smt2"; do
            cvc5 --fp-exp --parse-only "$q"
        done
        bitwuzla --parse-only "$out/$name.equiv.smt2"
        if [[ $op == tiny || $op == far ]]; then
            for solver in bitwuzla cvc5; do
                expect "$solver" "$out/$name.smt2" unsat 1
                expect "$solver" "$out/$name.equiv.smt2" unsat 1
            done
        fi
        translate original.ll "$name" z3-vectors "$vectors" > z3.smt2
        count=$(awk -v m="$mode" '$1==m{n++} END{print n+0}' "$vectors")
        ((count > 0))
        expect z3 z3.smt2 unsat "$count"
        translate original.ll "$name" z3-property "$model" > "$out/$name.z3.smt2"
        if [[ $op != eps && $op != fast ]]; then
            translate original.ll "$name" vectors "$vectors" > vectors.smt2
            expect bitwuzla vectors.smt2 unsat "$count"
        fi
        if [[ $op != sum && $op != product ]]; then
            echo "$name: $count binary64 vectors"
            continue
        fi
        ./tiny "$name" > cases
        translate original.ll "$name" tiny cases > tiny.smt2
        expect bitwuzla tiny.smt2 unsat 4096
        expect z3 tiny.smt2 unsat 4096
        echo "$name: $count binary64 vectors and 4096 integer-oracle cases"
    done
}
# Each lane gets isolated scratch files. Wait for all children and replay
# their output in registry order, even if an earlier lane failed.
root=$PWD
for ((first=0; first<${#families[@]}; first+=16)); do
    pids=()
    for pair in "${families[@]:first:16}"; do
        lane=$root/lane-${pair%:*}
        mkdir "$lane"
        (
            cd "$lane"
            ln -s "$root/original.ll" "$root/tiny" .
            check_family "$pair"
        ) > "$lane/log" 2>&1 &
        pids+=("$!")
    done
    failed=0
    for pid in "${pids[@]}"; do wait "$pid" || failed=1; done
    for pair in "${families[@]:first:16}"; do
        cat "$root/lane-${pair%:*}/log" | tee -a "$out/summary.txt"
    done
    ((failed == 0)) || exit 1
done

for mode in upward downward towardzero; do
    luajit "$scripts/sum.lua" "$mode" "$out/sum_$mode.equiv.smt2" \
        "$proofs/round_sum_$mode.smt2" "$out"
    for pair in sum:round_sum_step product:round_product_step; do
        op=${pair%:*} family=${pair#*:}
        translate original.ll "${op}_$mode" equivalence "$proofs/${family}_$mode.smt2" > "$out/${op}_step_$mode.equiv.smt2"
        cvc5 --fp-exp --parse-only "$out/${op}_step_$mode.equiv.smt2"
        bitwuzla --parse-only "$out/${op}_step_$mode.equiv.smt2"
        vectors=$proofs/vectors/$family.txt
        count=$(awk -v m="$mode" '$1==m{n++} END{print n+0}' "$vectors")
        ((count > 0))
        translate original.ll "${op}_$mode" z3-vectors "$vectors" > "${op}_step_$mode.z3.smt2"
        expect z3 "${op}_step_$mode.z3.smt2" unsat "$count"
        translate original.ll "${op}_$mode" vectors "$vectors" > "${op}_step_$mode.bw.smt2"
        expect bitwuzla "${op}_step_$mode.bw.smt2" unsat "$count"
    done
done
pids=()
for solver in bitwuzla cvc5 z3; do
    expect "$solver" "$out/sum_facts.smt2" unsat 1 & pids+=("$!")
    expect "$solver" "$out/sum_missing_nan.smt2" sat 1 & pids+=("$!")
    for mode in upward downward towardzero; do
        expect "$solver" "$out/sum_$mode.abstract.smt2" unsat 1 & pids+=("$!")
        expect "$solver" "$out/sum_$mode.join.smt2" unsat 1 & pids+=("$!")
        if [[ $solver != z3 ]]; then
            expect "$solver" "$out/product_$mode.smt2" unsat 1 & pids+=("$!")
        fi
    done
done
failed=0
for pid in "${pids[@]}"; do wait "$pid" || failed=1; done
((failed == 0)) || exit 1
echo 'Sum links and negative control checked in three solvers, product in two' >> "$out/summary.txt"
# Removing unused wide definitions must never drop a needed dependency.
sed '/^; claim/i (assert (= result (rscaled negative m e)))' \
    "$proofs/round_scaled_upward.smt2" > required.smt2
if translate original.ll scale_upward equivalence required.smt2 > partial 2>message; then exit 1; fi
grep -F 'omitted definition is referenced: rscaled' message
test ! -s partial
# An unguarded downward tiny comparison fails on a signaling NaN.
# Check this exact witness so a different failure cannot pass the control.
sed 's/^(assert (bvult (bvand xb #x7FF0000000000000) #x3E40000000000000))$/(assert (= xb #x7ff0000000000001))/' \
    "$out/tiny_downward.equiv.smt2" > outside.smt2
grep -Fx '(assert (= xb #x7ff0000000000001))' outside.smt2
expect bitwuzla outside.smt2 sat 1
echo 'Tiny and far properties and equivalences checked in two solvers' >> "$out/summary.txt"
# Require an actual counterexample after misrouting the positive step of
# step::to_up. Compiler or parser errors do not count as detection.
sed 's/let step = plus_minus!(u64, s > 0.0);/let step = plus_minus!(u64, s < 0.0);/' \
    "$library/src/rounding/step.rs" > broken_step.rs
! cmp -s broken_step.rs "$library/src/rounding/step.rs" || exit 1
mv broken_step.rs crate/src/rounding/step.rs
# The same IR build exercises a one-past-the-end complementary index.
# Every checked function must regain at least one bounds failure path.
sed 's/let ic = 32 - is;/let ic = 33 - is;/' "$library/src/sinpi/sincosn.rs" > broken_fold.rs
! cmp -s broken_fold.rs "$library/src/sinpi/sincosn.rs" || exit 1
mv broken_fold.rs crate/src/sinpi/sincosn.rs
build broken
check_quadrant broken.ll 1
echo 'No direct bounds panic in eight sinpi/cospi paths. All eight detected the overrun and missing output.' >> "$out/summary.txt"
translate broken.ll sum_upward property > broken.smt2
for solver in bitwuzla cvc5 z3; do
    expect "$solver" broken.smt2 sat 1
done
translate broken.ll sum_upward z3-property > broken-z3.smt2
expect z3 broken-z3.smt2 sat 1
# Unsupported FP semantics must fail before producing any query.
sed 's/ = fadd double / = fadd fast double /' original.ll > fast.ll
if translate fast.ll sum_upward property > partial 2>message; then exit 1; fi
grep -F 'unsupported instruction fadd fast' message
test ! -s partial
echo 'Broken Rust and unsupported fast math detected' >> "$out/summary.txt"
# The shift can be poison without making the result poison. A select
# forwards poison only from the chosen arm. Check both choices and an
# overflowing addition whose low bits alone would look correct.
cat > masked.ll <<'IR'
define noundef double @_RNvC0_12core_math_rs10sum_upward(double noundef %x, double noundef %y) unnamed_addr #0 !guid !1 {
start:
  %lost = lshr i128 1, 128
  %low = trunc i128 %lost to i64
  %chosen = select i1 false, i64 %low, i64 0
  %result = bitcast i64 %chosen to double
  ret double %result
}
IR
sed 's/select i1 false/select i1 true/' masked.ll > selected.ll
sed 's/lshr i128 1, 128/add nuw i64 -1, 1/;s/trunc i128 %lost to i64/add i64 %lost, 0/' selected.ll > overflow.ll
sed 's/add nuw/add/' overflow.ll > modular.ll
for case in masked selected overflow modular; do
    translate "$case.ll" sum_upward property > probe.smt2
    sed '/^(check-sat)/i (assert (= ab (_ bv0 64)))\n(assert (= bb (_ bv0 64)))' probe.smt2 > fixed.smt2
    case $case in
        selected|overflow) expect bitwuzla fixed.smt2 sat 1 ;;
        masked|modular) expect bitwuzla fixed.smt2 unsat 1 ;;
    esac
done
echo 'Masked and selected poison, modular and overflowing addition checked' >> "$out/summary.txt"
