; round_product::<TowardZero> (src/rounding.rs): for every pair of doubles a and b
; (their bits ab and bb), the result is the IEEE 754 product a * b rounded
; toward zero, NaN exactly where IEEE 754 gives NaN. The sign of the error
; a b - s comes from the sign bits of fma(-a, b, s) and fma(a, b, -s);
; crate::fma::fma is taken to be the IEEE fused multiply-add (the instruction,
; or libm::fma where there is none, which the tests exercise). This file
; states the code and asserts the negation of the claim: both solvers must
; answer unsat.
;
; anchor src/rounding.rs: pub(crate) fn round_product<R: Rounding>(a: f64, b: f64) -> f64 {
; anchor src/rounding.rs: let s = a * b;
; anchor src/rounding.rs: if !s.is_finite() {
; anchor src/rounding.rs: return if a.is_finite() && b.is_finite() {
; anchor src/rounding.rs: overflow::<R>(s < 0.0)
; anchor src/rounding.rs: let above = || crate::fma::fma(-a, b, s).is_sign_negative();
; anchor src/rounding.rs: let below = || crate::fma::fma(a, b, -s).is_sign_negative();
; anchor src/rounding.rs: LEAST_SUBNORMAL
; anchor src/rounding.rs: f64::from_bits(s.to_bits() + 1)
; anchor src/rounding.rs: f64::from_bits(s.to_bits() - 1)
; anchor src/rounding.rs: -next_up(-s)
; anchor src/rounding.rs: let magnitude = if infinity { f64::INFINITY } else { f64::MAX };
; anchor src/rounding.rs: if negative { -magnitude } else { magnitude }
; anchor src/rounding.rs: RoundingMode::TowardZero => (s < 0.0 && above(), s > 0.0 && below()),
; anchor src/rounding.rs: RoundingMode::TowardZero => false,
(set-logic QF_BVFP)
(declare-const ab (_ BitVec 64))
(declare-const bb (_ BitVec 64))
; sb: the bits of s where s is finite and nonzero, which next_up steps
(declare-const sb (_ BitVec 64))
(define-fun a () Float64 ((_ to_fp 11 53) ab))
(define-fun b () Float64 ((_ to_fp 11 53) bb))
(define-fun zero () Float64 (_ +zero 11 53))
(define-fun inf () Float64 (_ +oo 11 53))
(define-fun max () Float64 ((_ to_fp 11 53) #x7FEFFFFFFFFFFFFF))
(define-fun least () Float64 ((_ to_fp 11 53) #x0000000000000001))
(define-fun finite ((x Float64)) Bool (not (or (fp.isNaN x) (fp.isInfinite x))))
(define-fun s () Float64 (fp.mul RNE a b))
; is_sign_negative of a finite value: fp.isNegative (true for -0 too)
(define-fun above () Bool (fp.isNegative (fp.fma RNE (fp.neg a) b s)))
(define-fun below () Bool (fp.isNegative (fp.fma RNE a b (fp.neg s))))
; next_up(s): the least subnormal for a zero, bits + 1 above zero, bits - 1 below
(define-fun nextup () Float64 (ite (fp.isZero s) least ((_ to_fp 11 53) (ite (fp.gt s zero) (bvadd sb #x0000000000000001) (bvsub sb #x0000000000000001)))))
; next_down(s) = -next_up(-s); the bits of -s are sb with the sign flipped
(define-fun nsb () (_ BitVec 64) (bvxor sb #x8000000000000000))
(define-fun nextdown () Float64 (ite (fp.isZero s) (fp.neg least) (fp.neg ((_ to_fp 11 53) (ite (fp.gt (fp.neg s) zero) (bvadd nsb #x0000000000000001) (bvsub nsb #x0000000000000001))))))
(define-fun up () Bool (and (fp.lt s zero) above))
(define-fun down () Bool (and (fp.gt s zero) below))
; overflow::<R>(s < 0.0) for finite operands; otherwise s (NaN or the infinity)
(define-fun result () Float64
  (ite (not (finite s))
       (ite (and (finite a) (finite b)) (ite (fp.lt s zero) (fp.neg max) max) s)
       (ite up nextup (ite down nextdown s))))
(assert (=> (and (finite s) (not (fp.isZero s))) (= ((_ to_fp 11 53) sb) s)))
; claim (the definitions above are what the vectors check)
(assert (not (= result (fp.mul RTZ a b))))
(check-sat)
