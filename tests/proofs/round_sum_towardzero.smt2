; round_sum::<TowardZero> (src/rounding.rs): for every pair of doubles a and b
; (their bits ab and bb), the result is the IEEE 754 sum a + b rounded toward zero,
; NaN exactly where IEEE 754 gives NaN (SMT-LIB has one NaN: the claim says
; nothing of a NaN's sign or payload). This file states the code and asserts
; the negation of the claim: both solvers must answer unsat.
;
; anchor src/rounding.rs: pub(crate) fn round_sum<R: Rounding>(a: f64, b: f64) -> f64 {
; anchor src/rounding.rs: let s = a + b;
; anchor src/rounding.rs: if !s.is_finite() {
; anchor src/rounding.rs: return if a.is_finite() && b.is_finite() {
; anchor src/rounding.rs: overflow::<R>(s < 0.0)
; anchor src/rounding.rs: if s == 0.0 {
; anchor src/rounding.rs: let (big, small) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
; anchor src/rounding.rs: let e = small - (s - big);
; anchor src/rounding.rs: directed::<R>(s, e)
; anchor src/rounding.rs: f64::from_bits(s.to_bits() + 1)
; anchor src/rounding.rs: f64::from_bits(s.to_bits() - 1)
; anchor src/rounding.rs: -next_up(-s)
; anchor src/rounding.rs: let magnitude = if infinity { f64::INFINITY } else { f64::MAX };
; anchor src/rounding.rs: if negative { -magnitude } else { magnitude }
; anchor src/rounding.rs: RoundingMode::TowardZero => (s < 0.0) & (e > 0.0),
; anchor src/rounding.rs: RoundingMode::TowardZero => (s > 0.0) & (e < 0.0),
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
(define-fun finite ((x Float64)) Bool (not (or (fp.isNaN x) (fp.isInfinite x))))
(define-fun s () Float64 (fp.add RNE a b))
; Fast2Sum, the operand of larger magnitude first
(define-fun big () Float64 (ite (fp.geq (fp.abs a) (fp.abs b)) a b))
(define-fun small () Float64 (ite (fp.geq (fp.abs a) (fp.abs b)) b a))
(define-fun e () Float64 (fp.sub RNE small (fp.sub RNE s big)))
; next_up(s) for a finite nonzero s: bits + 1 if s > 0, bits - 1 if s < 0
(define-fun nextup () Float64 ((_ to_fp 11 53) (ite (fp.gt s zero) (bvadd sb #x0000000000000001) (bvsub sb #x0000000000000001))))
; next_down(s) = -next_up(-s); the bits of -s are sb with the sign flipped
(define-fun nsb () (_ BitVec 64) (bvxor sb #x8000000000000000))
(define-fun nextdown () Float64 (fp.neg ((_ to_fp 11 53) (ite (fp.gt (fp.neg s) zero) (bvadd nsb #x0000000000000001) (bvsub nsb #x0000000000000001)))))
(define-fun up () Bool (and (fp.lt s zero) (fp.gt e zero)))
(define-fun down () Bool (and (fp.gt s zero) (fp.lt e zero)))
(define-fun directed () Float64 (ite up nextup (ite down nextdown s)))
; overflow::<R>(s < 0.0) for finite operands; otherwise s (NaN or the infinity)
(define-fun result () Float64
  (ite (not (finite s))
       (ite (and (finite a) (finite b)) (ite (fp.lt s zero) (fp.neg max) max) s)
       (ite (fp.isZero s) s directed)))
(assert (=> (and (finite s) (not (fp.isZero s))) (= ((_ to_fp 11 53) sb) s)))
; claim (the definitions above are what the vectors check)
(assert (not (= result (fp.add RTZ a b))))
(check-sat)
