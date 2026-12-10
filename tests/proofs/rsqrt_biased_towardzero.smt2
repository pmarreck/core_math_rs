; rsqrt_with::<TowardZero> (src/rsqrt/mod.rs): where `fast` holds, the biased sum
; round_sum_biased(r, -dr, below_half_gap(r)) is r - dr rounded towardzero.
; For every pair of doubles r and dr (their bits rb and db): if the conditions
; of `fast` hold, the sum r + (-dr + bias) rounded to nearest, with the bias of
; the mode, is the IEEE 754 sum r - dr rounded towardzero. This file asserts the
; conditions and the negation of the conclusion: both solvers must answer unsat.
;
; anchor src/rsqrt/mod.rs: let de = (ir >> 52) as i32 - ((idr >> 52) & 0x7ff) as i32;
; anchor src/rsqrt/mod.rs: let d = idr.wrapping_add(18) & (!0u64 >> 13);
; anchor src/rsqrt/mod.rs: let refine = d <= 23 || de > 100;
; anchor src/rsqrt/mod.rs: let fast = R::MODE != RoundingMode::Nearest
; anchor src/rsqrt/mod.rs: && !refine
; anchor src/rsqrt/mod.rs: && de > 50
; anchor src/rsqrt/mod.rs: && (ir & (!0u64 >> 12)).wrapping_sub(8) < (1u64 << 52) - 16
; anchor src/rsqrt/mod.rs: && (ir >> 52).wrapping_sub(0x1fe) < 0x619 - 0x1fe;
; anchor src/rsqrt/mod.rs: Some(round_sum_biased::<R>(r, -dr, below_half_gap(r))),
; anchor src/rounding/biased_sum.rs: RoundingMode::TowardZero => -below_half_gap.copysign(a),
; anchor src/rounding/biased_sum.rs: a + (b + bias)
; anchor src/rounding/biased_sum.rs: f64::from_bits(((a.to_bits() & EXPONENT) - (54 << 52)) | FRACTION)
(set-logic QF_BVFP)
(declare-const rb (_ BitVec 64))
(declare-const db (_ BitVec 64))
(define-fun r () Float64 ((_ to_fp 11 53) rb))
(define-fun dr () Float64 ((_ to_fp 11 53) db))
; de and d, as i32 and u64 in the source (the values fit; signed comparisons)
(define-fun de () (_ BitVec 64) (bvsub (bvlshr rb #x0000000000000034) (bvand (bvlshr db #x0000000000000034) #x00000000000007FF)))
(define-fun d () (_ BitVec 64) (bvand (bvadd db #x0000000000000012) #x0007FFFFFFFFFFFF))
(define-fun refine () Bool (or (bvule d #x0000000000000017) (bvsgt de #x0000000000000064)))
(define-fun fast () Bool
  (and (not refine)
       (bvsgt de #x0000000000000032)
       (bvult (bvsub (bvand rb #x000FFFFFFFFFFFFF) #x0000000000000008) #x000FFFFFFFFFFFF0)
       (bvult (bvsub (bvlshr rb #x0000000000000034) #x00000000000001FE) #x000000000000041B)))
; below_half_gap(r): r's exponent field less 54, every fraction bit set
(define-fun beta () Float64 ((_ to_fp 11 53) (bvor (bvsub (bvand rb #x7FF0000000000000) #x0360000000000000) #x000FFFFFFFFFFFFF)))
(define-fun biased () Float64 (fp.add RNE r (fp.add RNE (fp.neg dr) (ite (fp.isNegative r) beta (fp.neg beta)))))
; claim (the definitions above are what the vectors check)
(assert fast)
(assert (not (= biased (fp.sub RTZ r dr))))
(check-sat)
