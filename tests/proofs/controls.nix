# The controls of the lemmas of tests/proofs, each a step of the flake's proof
# check (control.sh): the lemma with the text old replaced by new (old must be
# in it exactly once), on which each supported solver must answer sat. A control shows
# that the condition or value it changes is needed: without it the claim is
# false, so the lemma's unsat is not vacuous. Each vector family has a control
# of its own as well (vectors.sh). An optional assume, an SMT-LIB term asserted
# before (check-sat), names the operands of a counterexample that one solver
# finds and the other searches for too slowly, so that it need only confirm
# them.
#
# A control with rejects is a control of lemma.sh's own checks: lemma.sh must
# fail on the altered lemma with a message that holds that text. Every lemma
# has a control the solvers refute as well (the flake checks).
[
  # round_product: the error's sign read by comparison with zero (an error that
  # rounds to zero loses it), and from the wrong fused multiply-add.
  {
    name = "round-product-sign-by-comparison";
    lemma = "round_product_upward.smt2";
    old = "(define-fun above () Bool (fp.isNegative (fp.fma RNE (fp.neg a) b s)))";
    new = "(define-fun above () Bool (fp.lt (fp.fma RNE (fp.neg a) b s) zero))";
  }
  {
    name = "round-product-wrong-fma";
    lemma = "round_product_downward.smt2";
    old = "(define-fun below () Bool (fp.isNegative (fp.fma RNE a b (fp.neg s))))";
    new = "(define-fun below () Bool (fp.isNegative (fp.fma RNE (fp.neg a) b s)))";
  }
  # round_product: toward zero, an overflow to infinity in place of the largest
  # double.
  {
    name = "round-product-overflow-infinite";
    lemma = "round_product_towardzero.smt2";
    old = "(ite (fp.lt s zero) (fp.neg max) max)";
    new = "(ite (fp.lt s zero) (fp.neg inf) inf)";
  }
  # round_sum: Fast2Sum without the ordering by magnitude (exact only when the
  # first operand is the larger).
  {
    name = "round-sum-unordered";
    lemma = "round_sum_upward.smt2";
    old = "(define-fun big () Float64 (ite (fp.geq (fp.abs a) (fp.abs b)) a b))";
    new = "(define-fun big () Float64 a)";
  }
  # round_sum: an exact zero downward with the sign of round-to-nearest.
  {
    name = "round-sum-zero-sign";
    lemma = "round_sum_downward.smt2";
    old = "(ite (or (fp.isNegative a) (fp.isNegative b)) (fp.neg zero) s)";
    new = "s";
  }
  # round_sum: toward zero, an overflow to infinity in place of the largest double.
  {
    name = "round-sum-overflow-infinite";
    lemma = "round_sum_towardzero.smt2";
    old = "(ite (fp.lt s zero) (fp.neg max) max)";
    new = "(ite (fp.lt s zero) (fp.neg inf) inf)";
  }
  # rsqrt: r's fraction near an end of its binade, where the bias is half the
  # gap of the wrong binade.
  {
    name = "rsqrt-margin-dropped";
    lemma = "rsqrt_biased_upward.smt2";
    old = "(bvult (bvsub (bvand rb #x000FFFFFFFFFFFFF) #x0000000000000008) #x000FFFFFFFFFFFF0)";
    new = "true";
  }
  # rsqrt: r outside rsqrt's range, where de compares exponent fields of a
  # subnormal dr (the counterexample the first run found).
  {
    name = "rsqrt-range-dropped";
    lemma = "rsqrt_biased_downward.smt2";
    old = "(bvult (bvsub (bvlshr rb #x0000000000000034) #x00000000000001FE) #x000000000000041B)";
    new = "true";
  }
  # rsqrt: |dr| unbounded.
  {
    name = "rsqrt-de-bound-dropped";
    lemma = "rsqrt_biased_towardzero.smt2";
    old = "(bvsgt de #x0000000000000032)";
    new = "true";
  }
  # rsqrt: the C's test ignored, so sums near the grid take the biased path.
  {
    name = "rsqrt-test-dropped";
    lemma = "rsqrt_biased_upward.smt2";
    old = "(and (not refine)";
    new = "(and true";
  }
  # rsqrt: the claim in the other direction.
  {
    name = "rsqrt-mode-swapped";
    lemma = "rsqrt_biased_upward.smt2";
    old = "(fp.sub RTP r dr)";
    new = "(fp.sub RTN r dr)";
  }
  # cbrt: |y| near 1, the lower margin dropped alone (the gap halves below 1).
  {
    name = "cbrt-margin-dropped";
    lemma = "cbrt_biased_upward.smt2";
    old = "(fp.gt ay ((_ to_fp 11 53) #x3FF0000100000000))";
    new = "true";
  }
  # cbrt: |y| near 2, the upper margin dropped alone.
  {
    name = "cbrt-upper-margin-dropped";
    lemma = "cbrt_biased_towardzero.smt2";
    old = "(fp.lt ay ((_ to_fp 11 53) #x3FFFFFFF00000000))";
    new = "true";
  }
  # cbrt: |dy| unbounded.
  {
    name = "cbrt-bound-dropped";
    lemma = "cbrt_biased_downward.smt2";
    old = "(bvult (bvand db #x7FFFFFFFFFFFFFFF) #x3E70000000000000)";
    new = "true";
  }
  # cbrt: the C's test ignored.
  {
    name = "cbrt-test-dropped";
    lemma = "cbrt_biased_towardzero.smt2";
    old = "(assert (not second))";
    new = "(assert true)";
  }
  # cbrt: the bias 3% short of half the gap (2^-53 * 0.96875), so that sums
  # just above a double, too far from it for the C's test, round to it. (A
  # bias of the full half gap is no control: the sums it rounds away are on
  # the grid, where the residual is 0 and the C's test fires; both solvers
  # prove the lemma with it.)
  {
    name = "cbrt-bias-short";
    lemma = "cbrt_biased_upward.smt2";
    old = "#x3C9FFFFFFFFFFFFF";
    new = "#x3C9F000000000000";
  }
  # lemma.sh: a helper defined by a property rather than bound to the bits of a
  # double. No value of sb need meet it, and inputs for which none does would
  # leave the query without a word; form.lua refuses it.
  {
    name = "form-helper-by-property";
    lemma = "round_sum_upward.smt2";
    old = "(= ((_ to_fp 11 53) sb) s)))";
    new = "(fp.lt ((_ to_fp 11 53) sb) s)))";
    rejects = "does not bind a helper to the bits of a double";
  }
  # lemma.sh: a binding that depends on its own helper (nextup is sb + 1),
  # which no value may meet.
  {
    name = "form-binding-circular";
    lemma = "round_sum_downward.smt2";
    old = "(= ((_ to_fp 11 53) sb) s)))";
    new = "(= ((_ to_fp 11 53) sb) nextup)))";
    rejects = "the binding of sb depends on sb";
  }
  # lemma.sh: an argument declared after a helper, where the vectors would not
  # fix it.
  {
    name = "form-argument-after-helper";
    lemma = "round_product_upward.smt2";
    old = "(declare-const sb (_ BitVec 64))";
    new = "(declare-const sb (_ BitVec 64))\n(declare-const extra (_ BitVec 64))";
    rejects = "the argument extra declared after the helper sb";
  }
  # lemma.sh: a claim asserted rather than its negation.
  {
    name = "form-claim-not-negated";
    lemma = "rsqrt_biased_upward.smt2";
    old = "(assert (not (= biased (fp.sub RTP r dr))))";
    new = "(assert (= biased (fp.sub RTP r dr)))";
    rejects = "the last assertion is not the negation of the claim";
  }
  # lemma.sh: hypotheses no input meets, under which any claim is unsat.
  {
    name = "hypotheses-hold-for-nothing";
    lemma = "cbrt_biased_upward.smt2";
    old = "(assert fast)";
    new = "(assert (and fast (not fast)))";
    rejects = "its hypotheses: bitwuzla answered unsat, not sat";
  }
  # round_pair: eps below 2^-62, unchecked (a negative eps, the counterexample
  # SMT found before the check, made the test agree where the C's does not).
  {
    name = "round-pair-eps-unchecked";
    lemma = "round_pair_upward.smt2";
    old = "(fp.geq eps min_eps)";
    new = "true";
  }
  # round_pair: |fl| + 2 eps unbounded.
  {
    name = "round-pair-spread-unchecked";
    lemma = "round_pair_downward.smt2";
    old = "(fp.lt (fp.add RNE (fp.abs fl) (fp.mul RNE two eps)) max_spread)";
    new = "true";
  }
  # round_pair: fh near either end of [1, 2), where fh + fl may leave the binade.
  {
    name = "round-pair-margin-dropped";
    lemma = "round_pair_towardzero.smt2";
    old = "(define-fun inside () Bool (and (fp.gt fh (fp.add RNE one margin)) (fp.lt fh (fp.sub RNE two margin))))";
    new = "(define-fun inside () Bool true)";
  }
  # round_pair: the interval eps unwidened, narrower than the C's after its
  # rounding of fl + eps and fl - eps in the mode.
  {
    name = "round-pair-not-widened";
    lemma = "round_pair_towardzero.smt2";
    old = "(define-fun widened () Float64 (fp.add RNE eps (fp.mul RNE quarter eps)))";
    new = "(define-fun widened () Float64 eps)";
  }
  # round_pair_scaled: eps unchecked (a negative eps, or one far below the gap at fh,
  # made the two sums agree where the C's test does not), and the check that eps is
  # at least 4 units in the last place of |fl| + the half gap, whatever the mode.
  {
    name = "round-pair-scaled-eps-unchecked-upward";
    lemma = "round_pair_scaled_upward.smt2";
    old = "(fp.geq eps (fp.mul RNE ulps ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))";
    new = "true";
  }
  {
    name = "round-pair-scaled-eps-unchecked-downward";
    lemma = "round_pair_scaled_downward.smt2";
    old = "(fp.geq eps (fp.mul RNE ulps ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))";
    new = "true";
  }
  {
    name = "round-pair-scaled-eps-unchecked-towardzero";
    lemma = "round_pair_scaled_towardzero.smt2";
    old = "(fp.geq eps (fp.mul RNE ulps ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))";
    new = "true";
  }
  # round_pair_scaled: fh's exponent field unchecked (a subnormal fh, whose half gap
  # wraps around to -2^972, which an fl of 2^972 cancels: both sums give fh, the C's
  # test 2^972). Upward both solvers find it alone; cvc5 searches too long in the other
  # modes, so the operands (fh = 0x80000000 2^-1074, fl = 2^972, eps = 2^-255) are
  # given there.
  {
    name = "round-pair-scaled-field-unchecked-upward";
    lemma = "round_pair_scaled_upward.smt2";
    old = "(bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)";
    new = "true";
  }
  {
    name = "round-pair-scaled-field-unchecked-downward";
    lemma = "round_pair_scaled_downward.smt2";
    old = "(bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)";
    new = "true";
    assume = "(and (= fhb #x0000000080000000) (= flb #x7CB0000000000000) (= epsb #x3000000000000000))";
  }
  {
    name = "round-pair-scaled-field-unchecked-towardzero";
    lemma = "round_pair_scaled_towardzero.smt2";
    old = "(bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)";
    new = "true";
    assume = "(and (= fhb #x0000000080000000) (= flb #x7CB0000000000000) (= epsb #x3000000000000000))";
  }
  # round_pair_scaled: the interval not widened (eps alone, narrower than the C's
  # after its rounding of fl + eps and fl - eps in the mode).
  {
    name = "round-pair-scaled-not-widened-upward";
    lemma = "round_pair_scaled_upward.smt2";
    old = "(define-fun widened () Float64 (fp.add RNE eps eps))";
    new = "(define-fun widened () Float64 eps)";
  }
  {
    name = "round-pair-scaled-not-widened-downward";
    lemma = "round_pair_scaled_downward.smt2";
    old = "(define-fun widened () Float64 (fp.add RNE eps eps))";
    new = "(define-fun widened () Float64 eps)";
  }
  {
    name = "round-pair-scaled-not-widened-towardzero";
    lemma = "round_pair_scaled_towardzero.smt2";
    old = "(define-fun widened () Float64 (fp.add RNE eps eps))";
    new = "(define-fun widened () Float64 eps)";
  }
  # sinpi's scaled_test: the same three conditions as round_pair_scaled's, each dropped
  # in turn: eps's check, fh's exponent field, and the widening (w = 1, the ends
  # fma(+-eps, 1, shift)).
  {
    name = "scaled-test-eps-unchecked-upward";
    lemma = "scaled_test_upward.smt2";
    old = "(fp.geq eps (fp.mul RNE ((_ to_fp 11 53) #x3CD0000000000000) ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))";
    new = "true";
  }
  {
    name = "scaled-test-eps-unchecked-downward";
    lemma = "scaled_test_downward.smt2";
    old = "(fp.geq eps (fp.mul RNE ((_ to_fp 11 53) #x3CD0000000000000) ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))";
    new = "true";
  }
  {
    name = "scaled-test-eps-unchecked-towardzero";
    lemma = "scaled_test_towardzero.smt2";
    old = "(fp.geq eps (fp.mul RNE ((_ to_fp 11 53) #x3CD0000000000000) ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))";
    new = "true";
  }
  {
    name = "scaled-test-field-unchecked-upward";
    lemma = "scaled_test_upward.smt2";
    old = "(bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)";
    new = "true";
  }
  {
    name = "scaled-test-field-unchecked-downward";
    lemma = "scaled_test_downward.smt2";
    old = "(bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)";
    new = "true";
    assume = "(and (= fhb #x0000000080000000) (= flb #x7CB0000000000000) (= epsb #x3000000000000000))";
  }
  {
    name = "scaled-test-field-unchecked-towardzero";
    lemma = "scaled_test_towardzero.smt2";
    old = "(bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)";
    new = "true";
    assume = "(and (= fhb #x0000000080000000) (= flb #x7CB0000000000000) (= epsb #x3000000000000000))";
  }
  {
    name = "scaled-test-not-widened-upward";
    lemma = "scaled_test_upward.smt2";
    old = "(define-fun w () Float64 ((_ to_fp 11 53) #x4000000000000000))";
    new = "(define-fun w () Float64 ((_ to_fp 11 53) #x3FF0000000000000))";
  }
  {
    name = "scaled-test-not-widened-downward";
    lemma = "scaled_test_downward.smt2";
    old = "(define-fun w () Float64 ((_ to_fp 11 53) #x4000000000000000))";
    new = "(define-fun w () Float64 ((_ to_fp 11 53) #x3FF0000000000000))";
  }
  {
    name = "scaled-test-not-widened-towardzero";
    lemma = "scaled_test_towardzero.smt2";
    old = "(define-fun w () Float64 ((_ to_fp 11 53) #x4000000000000000))";
    new = "(define-fun w () Float64 ((_ to_fp 11 53) #x3FF0000000000000))";
  }
  # exact_fma's value: the exponent bias one off.
  {
    name = "exact-fma-value-bias";
    lemma = "exact_fma_value.smt2";
    old = "(_ bv1075 32)";
    new = "(_ bv1074 32)";
  }
  # exact_fma's decoded product: the value read from a's bits in place of
  # b's, solved whole at a = 1.5 and b = 2.
  {
    name = "exact-fma-decoded-product-wrong-operand";
    lemma = "exact_fma_decoded_product.smt2";
    old = "(mul128 (decoded_of ab) (decoded_of bb))";
    new = "(mul128 (decoded_of ab) (decoded_of ab))";
    assume = "(and (= ab #x3FF8000000000000) (= bb #x4000000000000000))";
  }
  # lemma.sh: a chain lemma whose uninterpreted function is defined otherwise
  # than in a lemma it follows from, so that the glue would take two functions
  # for one.
  {
    name = "chain-opaque-drift";
    lemma = "exact_fma_decoded_product.smt2";
    old = "(fp.mul RNE x y))";
    new = "(fp.mul RTP x y))";
    rejects = "defines the opaque function mul128 differently";
  }
  # chain.lua: an opaque function whose definition names another definition
  # (wide), which two lemmas could define differently under one text.
  {
    name = "chain-opaque-reference";
    lemma = "exact_fma_decoded_product.smt2";
    old = "(fp.mul RNE x y))";
    new = "(fp.mul RNE x (fp.add RNE y (wide (_ +zero 11 53)))))";
    rejects = "the opaque function mul128 names wide, which is not opaque";
  }
  # lemma.sh: a chain lemma missing a fact it needs: exact_fma_value at a twice
  # and never at b.
  {
    name = "chain-fact-missing";
    lemma = "exact_fma_decoded_product.smt2";
    old = "; by exact_fma_value ((xb bb))";
    new = "; by exact_fma_value ((xb ab))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  # exp2's step from the C's test at PAIR_EPS to its test at EPS: the two bounds
  # swapped (the test passing at the smaller EPS says nothing of it at the larger
  # PAIR_EPS; Bitwuzla finds it alone, cvc5 searched for over 7 minutes, so the
  # operands are given: fh = 1.5, fl = 0x1.fd70a3d70a3d7p-63, between EPS and PAIR_EPS,
  # where the test passes at the smaller and not at the larger), and the hypothesis
  # dropped (the test need not pass at all).
  {
    name = "exp2-eps-swapped-upward";
    lemma = "exp2_eps_upward.smt2";
    old = "(define-fun pair_eps () Float64 ((_ to_fp 11 53) #x3C10000000000000)) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun pair_eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000)) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C10000000000000))";
    assume = "(and (= fhb #x3FF8000000000000) (= flb #x3C0FD70A3D70A3D7))";
  }
  {
    name = "exp2-eps-hypothesis-dropped-upward";
    lemma = "exp2_eps_upward.smt2";
    old = "(assert (passes pair_eps))";
    new = "(assert true)";
  }
  {
    name = "exp2-eps-swapped-downward";
    lemma = "exp2_eps_downward.smt2";
    old = "(define-fun pair_eps () Float64 ((_ to_fp 11 53) #x3C10000000000000)) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun pair_eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000)) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C10000000000000))";
    assume = "(and (= fhb #x3FF8000000000000) (= flb #x3C0FD70A3D70A3D7))";
  }
  {
    name = "exp2-eps-hypothesis-dropped-downward";
    lemma = "exp2_eps_downward.smt2";
    old = "(assert (passes pair_eps))";
    new = "(assert true)";
  }
  {
    name = "exp2-eps-swapped-towardzero";
    lemma = "exp2_eps_towardzero.smt2";
    old = "(define-fun pair_eps () Float64 ((_ to_fp 11 53) #x3C10000000000000)) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun pair_eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000)) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C10000000000000))";
    assume = "(and (= fhb #x3FF8000000000000) (= flb #x3C0FD70A3D70A3D7))";
  }
  {
    name = "exp2-eps-hypothesis-dropped-towardzero";
    lemma = "exp2_eps_towardzero.smt2";
    old = "(assert (passes pair_eps))";
    new = "(assert true)";
  }
  # exp2's claim (exp2_fast_*), solved whole without the lemmas it follows from: the
  # C's EPS raised to 2^-58, above PAIR_EPS, where round_pair's result is no longer
  # the C's.
  {
    name = "exp2-fast-eps-above-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C50000000000000))";
  }
  {
    name = "exp2-fast-eps-above-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C50000000000000))";
  }
  {
    name = "exp2-fast-eps-above-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C50000000000000))";
  }
  # lemma.sh: exp2's chain with the C's EPS changed in the chain lemma alone (to
  # 2^-58), where it no longer meets the step's EPS: the glue is sat. And the
  # chain with the bound handed to round_pair at 2^-63, below round_pair's least eps
  # (2^-62), where round_pair gives no result for any input: the chain's
  # hypotheses hold for none.
  {
    name = "exp2-fast-eps-drift-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C50000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-eps-drift-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C50000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-eps-drift-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun eps () Float64 ((_ to_fp 11 53) #x3C50000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-pair-eps-below-least-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(define-fun pair_epsb () (_ BitVec 64) #x3C10000000000000)";
    new = "(define-fun pair_epsb () (_ BitVec 64) #x3C00000000000000)";
    rejects = "its hypotheses: bitwuzla answered unsat, not sat";
  }
  # exp2's claim in its narrow form (exp2_fast_*, from round_pair's lemma alone; the
  # step for every pair of doubles, exp2_eps_*, is the fallback). No control can drop
  # the fact it follows from and leave the glue sat: the claim is true on its own
  # (the glue without round_pair's fact is unsat too, measured upward: Bitwuzla 36 s,
  # cvc5 344 s; the fact at another eps: Bitwuzla 51 s), so a missing fact cannot make
  # the glue sat.
  # What the controls change instead is what the glue relates: the two bounds
  # swapped (round_pair then gets an eps below its least one and accepts nothing:
  # the chain's hypotheses hold for no input), each condition of round_pair's Some
  # dropped from the chain's copy (round_pair's fact no longer covers the copy's
  # inputs: the glue is sat), and each constant of the copy's conditions changed
  # (the copy differs from round_pair's lemma: sat).
  {
    name = "exp2-fast-bounds-swapped-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(define-fun pair_epsb () (_ BitVec 64) #x3C10000000000000) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun pair_epsb () (_ BitVec 64) #x3C0FD00000000000) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C10000000000000))";
    rejects = "its hypotheses: bitwuzla answered unsat, not sat";
  }
  {
    name = "exp2-fast-hypothesis-dropped-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(assert some)";
    new = "(assert true)";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-inside-dropped-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(and checked inside (fp.eq ub lb))";
    new = "(and checked (fp.eq ub lb))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-checked-dropped-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(and checked inside (fp.eq ub lb))";
    new = "(and inside (fp.eq ub lb))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-half-gap-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(define-fun half_gap () Float64 ((_ to_fp 11 53) #x3CA0000000000000))";
    new = "(define-fun half_gap () Float64 ((_ to_fp 11 53) #x3CB0000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-margin-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(define-fun margin () Float64 ((_ to_fp 11 53) #x3F40000000000000))";
    new = "(define-fun margin () Float64 ((_ to_fp 11 53) #x3F10000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-max-spread-upward";
    lemma = "exp2_fast_upward.smt2";
    old = "(define-fun max_spread () Float64 ((_ to_fp 11 53) #x3F2FFEA308AE246B))";
    new = "(define-fun max_spread () Float64 ((_ to_fp 11 53) #x3F5FFEA308AE246B))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-bounds-swapped-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(define-fun pair_epsb () (_ BitVec 64) #x3C10000000000000) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun pair_epsb () (_ BitVec 64) #x3C0FD00000000000) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C10000000000000))";
    rejects = "its hypotheses: bitwuzla answered unsat, not sat";
  }
  {
    name = "exp2-fast-hypothesis-dropped-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(assert some)";
    new = "(assert true)";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-inside-dropped-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(and checked inside (fp.eq ub lb))";
    new = "(and checked (fp.eq ub lb))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-checked-dropped-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(and checked inside (fp.eq ub lb))";
    new = "(and inside (fp.eq ub lb))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-half-gap-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(define-fun half_gap () Float64 ((_ to_fp 11 53) #x3CA0000000000000))";
    new = "(define-fun half_gap () Float64 ((_ to_fp 11 53) #x3CB0000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-margin-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(define-fun margin () Float64 ((_ to_fp 11 53) #x3F40000000000000))";
    new = "(define-fun margin () Float64 ((_ to_fp 11 53) #x3F10000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-max-spread-downward";
    lemma = "exp2_fast_downward.smt2";
    old = "(define-fun max_spread () Float64 ((_ to_fp 11 53) #x3F2FFEA308AE246B))";
    new = "(define-fun max_spread () Float64 ((_ to_fp 11 53) #x3F5FFEA308AE246B))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-bounds-swapped-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(define-fun pair_epsb () (_ BitVec 64) #x3C10000000000000) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))";
    new = "(define-fun pair_epsb () (_ BitVec 64) #x3C0FD00000000000) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C10000000000000))";
    rejects = "its hypotheses: bitwuzla answered unsat, not sat";
  }
  {
    name = "exp2-fast-hypothesis-dropped-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(assert some)";
    new = "(assert true)";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-inside-dropped-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(and checked inside (fp.eq ub lb))";
    new = "(and checked (fp.eq ub lb))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-checked-dropped-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(and checked inside (fp.eq ub lb))";
    new = "(and inside (fp.eq ub lb))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-half-gap-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(define-fun half_gap () Float64 ((_ to_fp 11 53) #x3CA0000000000000))";
    new = "(define-fun half_gap () Float64 ((_ to_fp 11 53) #x3CB0000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-margin-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(define-fun margin () Float64 ((_ to_fp 11 53) #x3F40000000000000))";
    new = "(define-fun margin () Float64 ((_ to_fp 11 53) #x3F10000000000000))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  {
    name = "exp2-fast-copy-max-spread-towardzero";
    lemma = "exp2_fast_towardzero.smt2";
    old = "(define-fun max_spread () Float64 ((_ to_fp 11 53) #x3F2FFEA308AE246B))";
    new = "(define-fun max_spread () Float64 ((_ to_fp 11 53) #x3F5FFEA308AE246B))";
    rejects = "the glue of its chain: bitwuzla answered sat";
  }
  # hypot_far: upward, the result without the step to the next double (the claim is false).
  {
    name = "hypot-far-result-unchanged-upward";
    lemma = "hypot_far_upward.smt2";
    old = "(define-fun result () Float64 ((_ to_fp 11 53) (bvadd ub #x0000000000000001)))";
    new = "(define-fun result () Float64 u)";
  }
  # hypot_far: the 27 binades of the C's test needed (with a nearer v the product is above an ulp of u).
  {
    name = "hypot-far-threshold-upward";
    lemma = "hypot_far_upward.smt2";
    old = "(assert (bvugt de #x01B0000000000000))";
    new = "(assert (bvugt de #x0000000000000000))";
  }
  # sincos_tiny: upward, the sine's neighbor taken on the wrong side (the claim is false).
  {
    name = "sincos-tiny-neighbor-swapped-upward";
    lemma = "sincos_tiny_upward.smt2";
    old = "(ite toward_zero (bvsub xb #x0000000000000001) xb)";
    new = "(ite toward_zero xb (bvsub xb #x0000000000000001))";
  }
  # sincos_tiny: upward, the range of 2^-27 needed (the cosine of a larger argument is not 1 or the double below).
  {
    name = "sincos-tiny-range-upward";
    lemma = "sincos_tiny_upward.smt2";
    old = "(assert (bvult (bvand xb #x7FF0000000000000) #x3E40000000000000))";
    new = "(assert (bvult (bvand xb #x7FF0000000000000) #x3E80000000000000))";
  }
  # hypot_far: downward, the result stepped up (the claim is false).
  {
    name = "hypot-far-result-stepped-downward";
    lemma = "hypot_far_downward.smt2";
    old = "(define-fun result () Float64 u)";
    new = "(define-fun result () Float64 ((_ to_fp 11 53) (bvadd ub #x0000000000000001)))";
  }
  # hypot_far: the 27 binades of the C's test needed (with a nearer v the product is above an ulp of u).
  {
    name = "hypot-far-threshold-downward";
    lemma = "hypot_far_downward.smt2";
    old = "(assert (bvugt de #x01B0000000000000))";
    new = "(assert (bvugt de #x0000000000000000))";
  }
  # sincos_tiny: downward, the sine's neighbor taken on the wrong side (the claim is false).
  {
    name = "sincos-tiny-neighbor-swapped-downward";
    lemma = "sincos_tiny_downward.smt2";
    old = "(ite toward_zero (bvsub xb #x0000000000000001) xb)";
    new = "(ite toward_zero xb (bvsub xb #x0000000000000001))";
  }
  # sincos_tiny: downward, the range of 2^-27 needed (the cosine of a larger argument is not 1 or the double below).
  {
    name = "sincos-tiny-range-downward";
    lemma = "sincos_tiny_downward.smt2";
    old = "(assert (bvult (bvand xb #x7FF0000000000000) #x3E40000000000000))";
    new = "(assert (bvult (bvand xb #x7FF0000000000000) #x3E80000000000000))";
  }
  # hypot_far: towardzero, the result stepped up (the claim is false).
  {
    name = "hypot-far-result-stepped-towardzero";
    lemma = "hypot_far_towardzero.smt2";
    old = "(define-fun result () Float64 u)";
    new = "(define-fun result () Float64 ((_ to_fp 11 53) (bvadd ub #x0000000000000001)))";
  }
  # hypot_far: the 27 binades of the C's test needed (with a nearer v the product is above an ulp of u).
  {
    name = "hypot-far-threshold-towardzero";
    lemma = "hypot_far_towardzero.smt2";
    old = "(assert (bvugt de #x01B0000000000000))";
    new = "(assert (bvugt de #x0000000000000000))";
  }
  # sincos_tiny: towardzero, the sine's neighbor taken on the wrong side (the claim is false).
  {
    name = "sincos-tiny-neighbor-swapped-towardzero";
    lemma = "sincos_tiny_towardzero.smt2";
    old = "(ite toward_zero (bvsub xb #x0000000000000001) xb)";
    new = "(ite toward_zero xb (bvsub xb #x0000000000000001))";
  }
  # sincos_tiny: towardzero, the range of 2^-27 needed (the cosine of a larger argument is not 1 or the double below).
  {
    name = "sincos-tiny-range-towardzero";
    lemma = "sincos_tiny_towardzero.smt2";
    old = "(assert (bvult (bvand xb #x7FF0000000000000) #x3E40000000000000))";
    new = "(assert (bvult (bvand xb #x7FF0000000000000) #x3E80000000000000))";
  }
  # round_div and round_scaled (round_div_*.smt2, round_scaled_*.smt2): each control alters a
  # definition or a hypothesis the lemma needs; those with rejects alter a chain lemma's use of the
  # lemmas it follows from, and lemma.sh must refuse it.
  # The exact quotient and its endpoints must agree on both directed cuts.
  {
    name = "round-div-cuts-no-sticky";
    lemma = "round_div_cuts.smt2";
    old = "(ite (= r 0) q (+ q 1))";
    new = "q";
  }
  {
    name = "round-div-cuts-sticky-on-exact";
    lemma = "round_div_cuts.smt2";
    old = "(ite (= r 0) q (+ q 1))";
    new = "(+ q 1)";
  }
  {
    name = "round-div-cuts-down-uses-upper";
    lemma = "round_div_cuts.smt2";
    old = "(<= t (* q d))";
    new = "(<= t (* hi d))";
  }
  {
    name = "round-div-cuts-remainder-too-large";
    lemma = "round_div_cuts.smt2";
    old = "(< r b)";
    new = "(<= r b)";
  }
  {
    name = "round-div-cuts-grid-too-fine";
    lemma = "round_div_cuts.smt2";
    old = "(or (= d 1) (< t 9007199254740992))";
    new = "true";
    assume = "(and (= q 9444732965739290427392) (= b 2) (= r 1) (= t 18889465931478580854785) (= d 2))";
  }
  # round_scaled: an exponent field of 2047 not taken as the overflow.
  {
    name = "round-scaled-overflow-boundary-upward";
    lemma = "round_scaled_upward.smt2";
    old = "(bvsge field (_ bv2047 64))";
    new = "(bvsgt field (_ bv2047 64))";
  }
  # round_scaled: the exponent's range dropped (the specification's power of two wraps).
  {
    name = "round-scaled-e-unbounded-upward";
    lemma = "round_scaled_upward.smt2";
    old = "(assert (bvsle e (_ bv2200 64)))";
    new = "(assert true)";
  }
  # round_scaled: the rounding away from zero never taken.
  {
    name = "round-scaled-no-goes-up-upward";
    lemma = "round_scaled_upward.smt2";
    old = "(define-fun goes-up () Bool (and (not negative) (distinct rem (_ bv0 128))))";
    new = "(define-fun goes-up () Bool false)";
  }
  # cell: q below 2^73, where doubles lie inside the cell.
  {
    name = "round-div-cell-small-q-upward";
    lemma = "round_div_cell_upward.smt2";
    old = "(assert (bvuge q (bvshl (_ bv1 128) (_ bv73 128))))";
    new = "(assert true)";
  }
  # cell: the lower end taken for a magnitude rounded up.
  {
    name = "round-div-cell-units-upward";
    lemma = "round_div_cell_upward.smt2";
    old = "(bvadd cq (_ bv1 128)) cq)))";
    new = "cq cq)))";
  }
  # special operands: the operands of the division in the mode swapped.
  {
    name = "round-div-special-swapped-upward";
    lemma = "round_div_special_upward.smt2";
    old = "(fp.div RTP x y))";
    new = "(fp.div RTP y x))";
  }
  # special operands: the restriction to them dropped (a finite quotient differs between modes).
  {
    name = "round-div-special-finite-upward";
    lemma = "round_div_special_upward.smt2";
    old = "(assert special)";
    new = "(assert true)";
  }
  # round_div: the specification's exponent one off (solved whole, at operands, where the code's result differs).
  {
    name = "round-div-chain-spec-shifted-upward";
    lemma = "round_div_upward.smt2";
    old = "(rcell negative q r ecell)))";
    new = "(rcell negative q r (bvadd ecell (_ bv1 64)))))";
    assume = "(and (= ab #x3f831b3225fb67ac) (= bb #x3fc33a2e37569df8) (= q #x00000000000003f98dd455e856e593e6) (= r #x000000000000000000101666eca0ab30))";
  }
  # round_div: the same, through the chain: the glue is sat, which lemma.sh refuses.
  {
    name = "round-div-chain-spec-shifted-glue-upward";
    lemma = "round_div_upward.smt2";
    old = "(rcell negative q r ecell)))";
    new = "(rcell negative q r (bvadd ecell (_ bv1 64)))))";
    rejects = "the glue of its chain";
  }
  # round_div: without the cell lemma the glue is sat.
  {
    name = "round-div-chain-cell-missing-upward";
    lemma = "round_div_upward.smt2";
    old = "; by round_div_cell_upward ((nb nb) (q q) (r r) (E ecell))";
    new = "";
    rejects = "the glue of its chain";
  }
  # round_div: without the special operands' lemma the glue is sat.
  {
    name = "round-div-chain-special-missing-upward";
    lemma = "round_div_upward.smt2";
    old = "; by round_div_special_upward ((ab ab) (bb bb))";
    new = "";
    rejects = "the glue of its chain";
  }
  # round_scaled: an exponent field of 2047 not taken as the overflow.
  {
    name = "round-scaled-overflow-boundary-downward";
    lemma = "round_scaled_downward.smt2";
    old = "(bvsge field (_ bv2047 64))";
    new = "(bvsgt field (_ bv2047 64))";
  }
  # round_scaled: the exponent's range dropped (the specification's power of two wraps).
  {
    name = "round-scaled-e-unbounded-downward";
    lemma = "round_scaled_downward.smt2";
    old = "(assert (bvsle e (_ bv2200 64)))";
    new = "(assert true)";
  }
  # round_scaled: the rounding away from zero never taken.
  {
    name = "round-scaled-no-goes-up-downward";
    lemma = "round_scaled_downward.smt2";
    old = "(define-fun goes-up () Bool (and negative (distinct rem (_ bv0 128))))";
    new = "(define-fun goes-up () Bool false)";
  }
  # cell: q below 2^73, where doubles lie inside the cell.
  {
    name = "round-div-cell-small-q-downward";
    lemma = "round_div_cell_downward.smt2";
    old = "(assert (bvuge q (bvshl (_ bv1 128) (_ bv73 128))))";
    new = "(assert true)";
  }
  # cell: the lower end taken for a magnitude rounded up.
  {
    name = "round-div-cell-units-downward";
    lemma = "round_div_cell_downward.smt2";
    old = "(bvadd cq (_ bv1 128)) cq)))";
    new = "cq cq)))";
  }
  # special operands: the operands of the division in the mode swapped.
  {
    name = "round-div-special-swapped-downward";
    lemma = "round_div_special_downward.smt2";
    old = "(fp.div RTN x y))";
    new = "(fp.div RTN y x))";
  }
  # special operands: the restriction to them dropped (a finite quotient differs between modes).
  {
    name = "round-div-special-finite-downward";
    lemma = "round_div_special_downward.smt2";
    old = "(assert special)";
    new = "(assert true)";
  }
  # round_div: the specification's exponent one off (solved whole, at operands, where the code's result differs).
  {
    name = "round-div-chain-spec-shifted-downward";
    lemma = "round_div_downward.smt2";
    old = "(rcell negative q r ecell)))";
    new = "(rcell negative q r (bvadd ecell (_ bv1 64)))))";
    assume = "(and (= ab #x3f831b3225fb67ac) (= bb #x3fc33a2e37569df8) (= q #x00000000000003f98dd455e856e593e6) (= r #x000000000000000000101666eca0ab30))";
  }
  # round_div: the same, through the chain: the glue is sat, which lemma.sh refuses.
  {
    name = "round-div-chain-spec-shifted-glue-downward";
    lemma = "round_div_downward.smt2";
    old = "(rcell negative q r ecell)))";
    new = "(rcell negative q r (bvadd ecell (_ bv1 64)))))";
    rejects = "the glue of its chain";
  }
  # round_div: without the cell lemma the glue is sat.
  {
    name = "round-div-chain-cell-missing-downward";
    lemma = "round_div_downward.smt2";
    old = "; by round_div_cell_downward ((nb nb) (q q) (r r) (E ecell))";
    new = "";
    rejects = "the glue of its chain";
  }
  # round_div: without the special operands' lemma the glue is sat.
  {
    name = "round-div-chain-special-missing-downward";
    lemma = "round_div_downward.smt2";
    old = "; by round_div_special_downward ((ab ab) (bb bb))";
    new = "";
    rejects = "the glue of its chain";
  }
  # round_scaled: an exponent field of 2047 not taken as the overflow.
  {
    name = "round-scaled-overflow-boundary-towardzero";
    lemma = "round_scaled_towardzero.smt2";
    old = "(bvsge field (_ bv2047 64))";
    new = "(bvsgt field (_ bv2047 64))";
  }
  # round_scaled: the exponent's range dropped (the specification's power of two wraps).
  {
    name = "round-scaled-e-unbounded-towardzero";
    lemma = "round_scaled_towardzero.smt2";
    old = "(assert (bvsle e (_ bv2200 64)))";
    new = "(assert true)";
  }
  # cell: q below 2^73, where doubles lie inside the cell.
  {
    name = "round-div-cell-small-q-towardzero";
    lemma = "round_div_cell_towardzero.smt2";
    old = "(assert (bvuge q (bvshl (_ bv1 128) (_ bv73 128))))";
    new = "(assert true)";
  }
  # cell: the upper end taken for a magnitude rounded down.
  {
    name = "round-div-cell-units-towardzero";
    lemma = "round_div_cell_towardzero.smt2";
    old = "(let ((units (ite (and false (distinct cr (_ bv0 128))) (bvadd cq (_ bv1 128)) cq)))";
    new = "(let ((units (bvadd cq (_ bv1 128))))";
  }
  # special operands: the operands of the division in the mode swapped.
  {
    name = "round-div-special-swapped-towardzero";
    lemma = "round_div_special_towardzero.smt2";
    old = "(fp.div RTZ x y))";
    new = "(fp.div RTZ y x))";
  }
  # special operands: the restriction to them dropped (a finite quotient differs between modes).
  {
    name = "round-div-special-finite-towardzero";
    lemma = "round_div_special_towardzero.smt2";
    old = "(assert special)";
    new = "(assert true)";
  }
  # round_div: the specification's exponent one off (solved whole, at operands, where the code's result differs).
  {
    name = "round-div-chain-spec-shifted-towardzero";
    lemma = "round_div_towardzero.smt2";
    old = "(rcell negative q r ecell)))";
    new = "(rcell negative q r (bvadd ecell (_ bv1 64)))))";
    assume = "(and (= ab #x3f831b3225fb67ac) (= bb #x3fc33a2e37569df8) (= q #x00000000000003f98dd455e856e593e6) (= r #x000000000000000000101666eca0ab30))";
  }
  # round_div: the same, through the chain: the glue is sat, which lemma.sh refuses.
  {
    name = "round-div-chain-spec-shifted-glue-towardzero";
    lemma = "round_div_towardzero.smt2";
    old = "(rcell negative q r ecell)))";
    new = "(rcell negative q r (bvadd ecell (_ bv1 64)))))";
    rejects = "the glue of its chain";
  }
  # round_div: without the cell lemma the glue is sat.
  {
    name = "round-div-chain-cell-missing-towardzero";
    lemma = "round_div_towardzero.smt2";
    old = "; by round_div_cell_towardzero ((nb nb) (q q) (r r) (E ecell))";
    new = "";
    rejects = "the glue of its chain";
  }
  # round_div: without the special operands' lemma the glue is sat.
  {
    name = "round-div-chain-special-missing-towardzero";
    lemma = "round_div_towardzero.smt2";
    old = "; by round_div_special_towardzero ((ab ab) (bb bb))";
    new = "";
    rejects = "the glue of its chain";
  }
  # range: the division's defining property dropped (q may be small).
  {
    name = "round-div-range-no-division";
    lemma = "round_div_range.smt2";
    old = "(assert divided)";
    new = "(assert true)";
  }
  # range: the exponent's upper bound lowered below 1970, the value at the largest dividend and the least divisor.
  {
    name = "round-div-range-e-bound";
    lemma = "round_div_range.smt2";
    old = "(bvsle e (_ bv2200 64))";
    new = "(bvsle e (_ bv1900 64))";
    assume = "(and (= ab #x7FE0000000000000) (= bb #x0000000000000001) (= q #x40000000000000000000000000000000) (= r #x00000000000000000000000000000000))";
  }
  # range: the quotient's lower bound raised by a bit.
  {
    name = "round-div-range-q-bound";
    lemma = "round_div_range.smt2";
    old = "(_ bv73 128)";
    new = "(_ bv74 128)";
    assume = "(and (= ab #x3FF0000000000000) (= bb #x7FEFFFFFFFFFFFFF) (= q #x00000000000002000000000000100000) (= r #x00000000000000000000000000100000))";
  }
  # round_pair_scaled_fast_guard: each bound of the fast guard loosened, and a
  # wrong shift sign, must violate the implication to round_pair_scaled.
  {
    name = "round-pair-scaled-fast-guard-fl-too-large";
    lemma = "round_pair_scaled_fast_guard.smt2";
    old = "#x3ECF000000000000";
    new = "#x3EE0000000000000";
  }
  {
    name = "round-pair-scaled-fast-guard-min-eps-too-small";
    lemma = "round_pair_scaled_fast_guard.smt2";
    old = "#x3BA0000000000000";
    new = "#x3B90000000000000";
  }
  {
    name = "round-pair-scaled-fast-guard-span-too-wide";
    lemma = "round_pair_scaled_fast_guard.smt2";
    old = "#x00000020";
    new = "#x00000200";
  }
  {
    name = "round-pair-scaled-fast-guard-wrong-shift";
    lemma = "round_pair_scaled_fast_guard.smt2";
    old = "(bvsub (bvor top12 #x00000800) #x00000035)";
    new = "(bvsub fh_exp #x00000035)";
  }
  # round_pair_scaled_fast: solved whole with widening dropped (eps alone), and
  # chain controls dropping the guard lemma or drifting the fl bound.
  {
    name = "round-pair-scaled-fast-not-widened-upward";
    lemma = "round_pair_scaled_fast_upward.smt2";
    old = "(define-fun widened () Float64 (fp.add RNE eps eps))";
    new = "(define-fun widened () Float64 eps)";
  }
  {
    name = "round-pair-scaled-fast-not-widened-downward";
    lemma = "round_pair_scaled_fast_downward.smt2";
    old = "(define-fun widened () Float64 (fp.add RNE eps eps))";
    new = "(define-fun widened () Float64 eps)";
  }
  {
    name = "round-pair-scaled-fast-not-widened-towardzero";
    lemma = "round_pair_scaled_fast_towardzero.smt2";
    old = "(define-fun widened () Float64 (fp.add RNE eps eps))";
    new = "(define-fun widened () Float64 eps)";
  }
  {
    name = "round-pair-scaled-fast-wrong-mode-glue-upward";
    lemma = "round_pair_scaled_fast_upward.smt2";
    old = "(define-fun cub () Float64 (fp.add RTP fh (fp.add RTP fl eps)))";
    new = "(define-fun cub () Float64 (fp.add RTN fh (fp.add RTN fl eps)))";
    rejects = "the glue of its chain";
  }
  # decide_exact (Fast2Sum with the larger operand first): the smaller operand
  # taken as the second whatever the order of the magnitudes (exact only when
  # the first is the larger).
  {
    name = "decide-tail-unordered";
    lemma = "decide_tail_exact.smt2";
    old = "(define-fun small () Float64 (ite (fp.geq (fp.abs fh) (fp.abs fl)) fl fh))";
    new = "(define-fun small () Float64 fl)";
    assume = "(and (= fhb #x7720000000000010) (= flb #x7A2FFFFFFFFFFFFF))";
  }
  # decide_exact: a pair whose sum overflows has an infinite tail (TwoSum's was
  # NaN), which is not the error of the sum.
  {
    name = "decide-tail-overflow-unguarded";
    lemma = "decide_tail_exact.smt2";
    old = "(assert (not (fp.isInfinite s)))";
    new = "";
    assume = "(and (= fhb #x7FEFFFFFFFFFFFFF) (= flb #x7FEFFFFFFFFFFFFF))";
  }
  # decide_exact: the test that the sum is finite dropped from the decision
  # (an overflowing pair then decides from an infinite tail).
  {
    name = "decide-exact-finite-test-dropped-upward";
    lemma = "decide_exact_upward.smt2";
    old = "(define-fun some () Bool (and (fp.gt (fp.abs e) eps) (not (fp.isInfinite s)) (not (fp.isNaN s))))";
    new = "(define-fun some () Bool (fp.gt (fp.abs e) eps))";
  }
  # decide_exact: the test that the sum is finite dropped from the decision
  # (an overflowing pair then decides from an infinite tail).
  {
    name = "decide-exact-finite-test-dropped-downward";
    lemma = "decide_exact_downward.smt2";
    old = "(define-fun some () Bool (and (fp.gt (fp.abs e) eps) (not (fp.isInfinite s)) (not (fp.isNaN s))))";
    new = "(define-fun some () Bool (fp.gt (fp.abs e) eps))";
  }
  # decide_exact: the test that the sum is finite dropped from the decision
  # (an overflowing pair then decides from an infinite tail).
  {
    name = "decide-exact-finite-test-dropped-towardzero";
    lemma = "decide_exact_towardzero.smt2";
    old = "(define-fun some () Bool (and (fp.gt (fp.abs e) eps) (not (fp.isInfinite s)) (not (fp.isNaN s))))";
    new = "(define-fun some () Bool (fp.gt (fp.abs e) eps))";
  }
  # decide_exact: the bound on the tail (2 |e| at most the gap on e's side)
  # dropped, where the eps-ball can leave the interval between the doubles.
  {
    name = "decide-inside-bound-dropped-upward";
    lemma = "decide_inside_upward.smt2";
    old = "(assert bounded)";
    new = "";
  }
  # decide_exact: the bound on the tail (2 |e| at most the gap on e's side)
  # dropped, where the eps-ball can leave the interval between the doubles.
  {
    name = "decide-inside-bound-dropped-downward";
    lemma = "decide_inside_downward.smt2";
    old = "(assert bounded)";
    new = "";
  }
  # decide_exact: the bound on the tail (2 |e| at most the gap on e's side)
  # dropped, where the eps-ball can leave the interval between the doubles.
  {
    name = "decide-inside-bound-dropped-towardzero";
    lemma = "decide_inside_towardzero.smt2";
    old = "(assert bounded)";
    new = "";
  }
  # decide_exact: the bound is 2 |e| at most the gap; 4 |e| at most the gap is
  # false (the error of a rounding to nearest can be half the gap).
  {
    name = "decide-tail-bounded-factor-four";
    lemma = "decide_tail_bounded.smt2";
    old = "(define-fun two () Float64 ((_ to_fp 11 53) #x4000000000000000))";
    new = "(define-fun two () Float64 ((_ to_fp 11 53) #x4010000000000000))";
  }
  # step (f64): the upward step taken for a negative number, not a positive one.
  {
    name = "step-f64-up-for-negative";
    lemma = "step_f64.smt2";
    old = "(plus_minus (fp.gt x (_ +zero 11 53)))";
    new = "(plus_minus (fp.lt x (_ +zero 11 53)))";
  }
  # step (f64): a zero not sent to the least subnormal.
  {
    name = "step-f64-zero-not-to-least-subnormal";
    lemma = "step_f64.smt2";
    old = "(bvand (bvsub #x0000000000000001 xb) (mask (fp.isZero x)))";
    new = "(bvand (bvsub #x0000000000000000 xb) (mask (fp.isZero x)))";
  }
  # step (f64): both conditions at once taking both steps (up must win).
  {
    name = "step-f64-down-without-excluding-up";
    lemma = "step_f64.smt2";
    old = "(mask (and d (not u)))";
    new = "(mask d)";
  }
  # step (f32): the upward step taken for a negative number, not a positive one.
  {
    name = "step-f32-up-for-negative";
    lemma = "step_f32.smt2";
    old = "(plus_minus (fp.gt x (_ +zero 8 24)))";
    new = "(plus_minus (fp.lt x (_ +zero 8 24)))";
  }
  # step (f32): a zero not sent to the least subnormal.
  {
    name = "step-f32-zero-not-to-least-subnormal";
    lemma = "step_f32.smt2";
    old = "(bvand (bvsub #x00000001 xb) (mask (fp.isZero x)))";
    new = "(bvand (bvsub #x00000000 xb) (mask (fp.isZero x)))";
  }
  # step (f32): both conditions at once taking both steps (up must win).
  {
    name = "step-f32-down-without-excluding-up";
    lemma = "step_f32.smt2";
    old = "(mask (and d (not u)))";
    new = "(mask d)";
  }
  # round_sum_step_upward: the step's lemma used at the wrong up condition, so the glue is sat.
  {
    name = "round_sum_step-upward-glue-up-flipped";
    lemma = "round_sum_step_upward.smt2";
    old = "(ite up_condition #b1 #b0)";
    new = "(ite up_condition #b0 #b1)";
    rejects = "the glue of its chain";
  }
  # round_sum_step_upward: the code's step given its conditions swapped, so the glue is sat.
  {
    name = "round_sum_step-upward-glue-code-swapped";
    lemma = "round_sum_step_upward.smt2";
    old = "(step_bits s sb up down)";
    new = "(step_bits s sb down up)";
    rejects = "the glue of its chain";
  }
  # round_sum_step_upward: the claim negated (a result that is not the IEEE one).
  {
    name = "round_sum_step-upward-claim-negated";
    lemma = "round_sum_step_upward.smt2";
    old = "(= result (add_upward a b))";
    new = "(= result (fp.neg (add_upward a b)))";
    assume = "(and (= ab #x3FF0000000000000) (= bb #x3FF0000000000000))";
  }
  # round_sum_step_downward: the step's lemma used at the wrong up condition, so the glue is sat.
  {
    name = "round_sum_step-downward-glue-up-flipped";
    lemma = "round_sum_step_downward.smt2";
    old = "(ite up_condition #b1 #b0)";
    new = "(ite up_condition #b0 #b1)";
    rejects = "the glue of its chain";
  }
  # round_sum_step_downward: the code's step given its conditions swapped, so the glue is sat.
  {
    name = "round_sum_step-downward-glue-code-swapped";
    lemma = "round_sum_step_downward.smt2";
    old = "(step_bits s sb up down)";
    new = "(step_bits s sb down up)";
    rejects = "the glue of its chain";
  }
  # round_sum_step_downward: the claim negated (a result that is not the IEEE one).
  {
    name = "round_sum_step-downward-claim-negated";
    lemma = "round_sum_step_downward.smt2";
    old = "(= result (add_downward a b))";
    new = "(= result (fp.neg (add_downward a b)))";
    assume = "(and (= ab #x3FF0000000000000) (= bb #x3FF0000000000000))";
  }
  # round_sum_step_towardzero: the step's lemma used at the wrong up condition, so the glue is sat.
  {
    name = "round_sum_step-towardzero-glue-up-flipped";
    lemma = "round_sum_step_towardzero.smt2";
    old = "(ite up_condition #b1 #b0)";
    new = "(ite up_condition #b0 #b1)";
    rejects = "the glue of its chain";
  }
  # round_sum_step_towardzero: the code's step given its conditions swapped, so the glue is sat.
  {
    name = "round_sum_step-towardzero-glue-code-swapped";
    lemma = "round_sum_step_towardzero.smt2";
    old = "(step_bits s sb up down)";
    new = "(step_bits s sb down up)";
    rejects = "the glue of its chain";
  }
  # round_sum_step_towardzero: the claim negated (a result that is not the IEEE one).
  {
    name = "round_sum_step-towardzero-claim-negated";
    lemma = "round_sum_step_towardzero.smt2";
    old = "(= result (add_towardzero a b))";
    new = "(= result (fp.neg (add_towardzero a b)))";
    assume = "(and (= ab #x3FF0000000000000) (= bb #x3FF0000000000000))";
  }
  # round_product_step_upward: the step's lemma used at the wrong up condition, so the glue is sat.
  {
    name = "round_product_step-upward-glue-up-flipped";
    lemma = "round_product_step_upward.smt2";
    old = "(ite up_condition #b1 #b0)";
    new = "(ite up_condition #b0 #b1)";
    rejects = "the glue of its chain";
  }
  # round_product_step_upward: the code's step given its conditions swapped, so the glue is sat.
  {
    name = "round_product_step-upward-glue-code-swapped";
    lemma = "round_product_step_upward.smt2";
    old = "(step_bits s sb up down)";
    new = "(step_bits s sb down up)";
    rejects = "the glue of its chain";
  }
  # round_product_step_upward: the claim negated (a result that is not the IEEE one).
  {
    name = "round_product_step-upward-claim-negated";
    lemma = "round_product_step_upward.smt2";
    old = "(= result (mul_upward a b))";
    new = "(= result (fp.neg (mul_upward a b)))";
    assume = "(and (= ab #x3FF0000000000000) (= bb #x3FF0000000000000))";
  }
  # round_product_step_downward: the step's lemma used at the wrong up condition, so the glue is sat.
  {
    name = "round_product_step-downward-glue-up-flipped";
    lemma = "round_product_step_downward.smt2";
    old = "(ite up_condition #b1 #b0)";
    new = "(ite up_condition #b0 #b1)";
    rejects = "the glue of its chain";
  }
  # round_product_step_downward: the code's step given its conditions swapped, so the glue is sat.
  {
    name = "round_product_step-downward-glue-code-swapped";
    lemma = "round_product_step_downward.smt2";
    old = "(step_bits s sb up down)";
    new = "(step_bits s sb down up)";
    rejects = "the glue of its chain";
  }
  # round_product_step_downward: the claim negated (a result that is not the IEEE one).
  {
    name = "round_product_step-downward-claim-negated";
    lemma = "round_product_step_downward.smt2";
    old = "(= result (mul_downward a b))";
    new = "(= result (fp.neg (mul_downward a b)))";
    assume = "(and (= ab #x3FF0000000000000) (= bb #x3FF0000000000000))";
  }
  # round_product_step_towardzero: the step's lemma used at the wrong up condition, so the glue is sat.
  {
    name = "round_product_step-towardzero-glue-up-flipped";
    lemma = "round_product_step_towardzero.smt2";
    old = "(ite up_condition #b1 #b0)";
    new = "(ite up_condition #b0 #b1)";
    rejects = "the glue of its chain";
  }
  # round_product_step_towardzero: the code's step given its conditions swapped, so the glue is sat.
  {
    name = "round_product_step-towardzero-glue-code-swapped";
    lemma = "round_product_step_towardzero.smt2";
    old = "(step_bits s sb up down)";
    new = "(step_bits s sb down up)";
    rejects = "the glue of its chain";
  }
  # round_product_step_towardzero: the claim negated (a result that is not the IEEE one).
  {
    name = "round_product_step-towardzero-claim-negated";
    lemma = "round_product_step_towardzero.smt2";
    old = "(= result (mul_towardzero a b))";
    new = "(= result (fp.neg (mul_towardzero a b)))";
    assume = "(and (= ab #x3FF0000000000000) (= bb #x3FF0000000000000))";
  }
]
