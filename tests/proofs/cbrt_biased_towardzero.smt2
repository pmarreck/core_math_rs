; cbrt_with::<TowardZero> (src/cbrt/mod.rs): where `fast` holds and the C's test
; does not send the argument to the second iteration, the biased sum
; round_sum_biased(y, -dy, 2^-53 (1 - 2^-53)) is y - dy rounded towardzero.
; For every pair of doubles y and dy (their bits yb and db): if the conditions
; of `fast` hold and the test on the residual (y - y1) - dy (OFF[rm] = 0 in the
; directed modes) does not fire, y1 is the IEEE 754 sum y - dy rounded
; towardzero. This file asserts the conditions and the negation of the conclusion:
; both solvers must answer unsat.
;
; anchor src/cbrt/mod.rs: let ay = y.abs();
; anchor src/cbrt/mod.rs: let fast = R::MODE != RoundingMode::Nearest
; anchor src/cbrt/mod.rs: && ay > b(0x3ff0_0001_0000_0000) // 1 + 2^-20
; anchor src/cbrt/mod.rs: && ay < b(0x3fff_ffff_0000_0000) // 2 - 2^-20
; anchor src/cbrt/mod.rs: && dy.to_bits() & (!0u64 >> 1) < 0x3e70_0000_0000_0000; // |dy| < 2^-24
; anchor src/cbrt/mod.rs: round_sum_biased::<R>(y, -dy, b(0x3c9f_ffff_ffff_ffff))
; anchor src/cbrt/mod.rs: let (mut residual, mut second) = first_test(y, y1, dy, OFF[rm]);
; anchor src/cbrt/mod.rs: let residual = (y - y1) - dy;
; anchor src/cbrt/mod.rs: let ady = residual.abs();
; anchor src/cbrt/mod.rs: let ady0 = (ady - off).abs();
; anchor src/cbrt/mod.rs: let ady1 = (ady - (b(0x3cb0000000000000) + off)).abs(); // 0x1p-52
; anchor src/cbrt/mod.rs: let second = ady0 < b(0x3b40000000000000) || ady1 < b(0x3b40000000000000); // 0x1p-75
; anchor src/cbrt/mod.rs: b(0x3ca0000000000000),
; anchor src/cbrt/mod.rs: b(0x0000000000000000),
; anchor src/cbrt/mod.rs: RoundingMode::Downward => 1,
; anchor src/cbrt/mod.rs: RoundingMode::Upward => 2,
; anchor src/cbrt/mod.rs: RoundingMode::TowardZero => 3,
; anchor src/rounding/biased_sum.rs: RoundingMode::TowardZero => -below_half_gap.copysign(a),
; anchor src/rounding/biased_sum.rs: a + (b + bias)
(set-logic QF_BVFP)
(declare-const yb (_ BitVec 64))
(declare-const db (_ BitVec 64))
(define-fun y () Float64 ((_ to_fp 11 53) yb))
(define-fun dy () Float64 ((_ to_fp 11 53) db))
(define-fun ay () Float64 (fp.abs y))
(define-fun fast () Bool
  (and (fp.gt ay ((_ to_fp 11 53) #x3FF0000100000000))
       (fp.lt ay ((_ to_fp 11 53) #x3FFFFFFF00000000))
       (bvult (bvand db #x7FFFFFFFFFFFFFFF) #x3E70000000000000)))
(define-fun beta () Float64 ((_ to_fp 11 53) #x3C9FFFFFFFFFFFFF))
(define-fun y1 () Float64 (fp.add RNE y (fp.add RNE (fp.neg dy) (ite (fp.isNegative y) beta (fp.neg beta)))))
(define-fun residual () Float64 (fp.sub RNE (fp.sub RNE y y1) dy))
(define-fun ady () Float64 (fp.abs residual))
(define-fun off () Float64 ((_ to_fp 11 53) #x0000000000000000))
(define-fun ady0 () Float64 (fp.abs (fp.sub RNE ady off)))
(define-fun ady1 () Float64 (fp.abs (fp.sub RNE ady (fp.add RNE ((_ to_fp 11 53) #x3CB0000000000000) off))))
(define-fun second () Bool (or (fp.lt ady0 ((_ to_fp 11 53) #x3B40000000000000)) (fp.lt ady1 ((_ to_fp 11 53) #x3B40000000000000))))
; claim (the definitions above are what the vectors check)
(assert fast)
(assert (not second))
(assert (not (= y1 (fp.sub RTZ y dy))))
(check-sat)
