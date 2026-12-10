# The controls of the lemmas, sourced by run.sh: each copies a lemma with one
# text replaced (exactly once) and requires both solvers to answer sat. A
# control shows that the condition or value it changes is needed: without it
# the claim is false, so the lemma's unsat is not vacuous.
proof_controls() {
    # round_product: the error's sign read by comparison with zero (an error
    # that rounds to zero loses it), and from the wrong fused multiply-add.
    proof_control round-product-sign-by-comparison round_product_upward.smt2 \
        '(define-fun above () Bool (fp.isNegative (fp.fma RNE (fp.neg a) b s)))' \
        '(define-fun above () Bool (fp.lt (fp.fma RNE (fp.neg a) b s) zero))'
    proof_control round-product-wrong-fma round_product_downward.smt2 \
        '(define-fun below () Bool (fp.isNegative (fp.fma RNE a b (fp.neg s))))' \
        '(define-fun below () Bool (fp.isNegative (fp.fma RNE (fp.neg a) b s)))'
    # round_sum: Fast2Sum without the ordering by magnitude (exact only when
    # the first operand is the larger).
    proof_control round-sum-unordered round_sum_upward.smt2 \
        '(define-fun big () Float64 (ite (fp.geq (fp.abs a) (fp.abs b)) a b))' '(define-fun big () Float64 a)'
    # round_sum: an exact zero downward with the sign of round-to-nearest.
    proof_control round-sum-zero-sign round_sum_downward.smt2 \
        '(ite (or (fp.isNegative a) (fp.isNegative b)) (fp.neg zero) s)' 's'
    # round_sum: toward zero, an overflow to infinity in place of the largest double.
    proof_control round-sum-overflow-infinite round_sum_towardzero.smt2 \
        '(ite (fp.lt s zero) (fp.neg max) max)' '(ite (fp.lt s zero) (fp.neg inf) inf)'
    # rsqrt: r's fraction near an end of its binade, where the bias is half
    # the gap of the wrong binade.
    proof_control rsqrt-margin-dropped rsqrt_biased_upward.smt2 \
        '(bvult (bvsub (bvand rb #x000FFFFFFFFFFFFF) #x0000000000000008) #x000FFFFFFFFFFFF0)' 'true'
    # rsqrt: r outside rsqrt's range, where de compares exponent fields of a
    # subnormal dr (the counterexample the first run found).
    proof_control rsqrt-range-dropped rsqrt_biased_downward.smt2 \
        '(bvult (bvsub (bvlshr rb #x0000000000000034) #x00000000000001FE) #x000000000000041B)' 'true'
    # rsqrt: |dr| unbounded.
    proof_control rsqrt-de-bound-dropped rsqrt_biased_towardzero.smt2 \
        '(bvsgt de #x0000000000000032)' 'true'
    # rsqrt: the C's test ignored, so sums near the grid take the biased path.
    proof_control rsqrt-test-dropped rsqrt_biased_upward.smt2 '(and (not refine)' '(and true'
    # rsqrt: the claim in the other direction.
    proof_control rsqrt-mode-swapped rsqrt_biased_upward.smt2 '(fp.sub RTP r dr)' '(fp.sub RTN r dr)'
    # cbrt: |y| near 1, the lower margin dropped alone (the gap halves below 1).
    proof_control cbrt-margin-dropped cbrt_biased_upward.smt2 \
        '(fp.gt ay ((_ to_fp 11 53) #x3FF0000100000000))' 'true'
    # cbrt: |y| near 2, the upper margin dropped alone.
    proof_control cbrt-upper-margin-dropped cbrt_biased_towardzero.smt2 \
        '(fp.lt ay ((_ to_fp 11 53) #x3FFFFFFF00000000))' 'true'
    # cbrt: |dy| unbounded.
    proof_control cbrt-bound-dropped cbrt_biased_downward.smt2 \
        '(bvult (bvand db #x7FFFFFFFFFFFFFFF) #x3E70000000000000)' 'true'
    # cbrt: the C's test ignored.
    proof_control cbrt-test-dropped cbrt_biased_towardzero.smt2 '(assert (not second))' '(assert true)'
    # cbrt: the bias 3% short of half the gap (2^-53 * 0.96875), so that sums just above a
    # double, too far from it for the C's test, round to it. (A bias of the full half gap is no
    # control: the sums it rounds away are on the grid, where the residual is 0 and the C's test
    # fires; both solvers prove the lemma with it.)
    proof_control cbrt-bias-short cbrt_biased_upward.smt2 '#x3C9FFFFFFFFFFFFF' '#x3C9F000000000000'
}
