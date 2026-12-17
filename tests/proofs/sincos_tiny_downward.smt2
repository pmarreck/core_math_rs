; sincos's tiny range, downward (src/sincos/mod.rs, tiny): for every double x with exponent field
; below 0x3e4 (|x| < 2^-27, zeros and subnormals included; the C's e < 0x3ff-27), the sine is
; the C's fma(x, -0x1p-54, x) (x itself for a zero) and the cosine its fma(x, -x, 1.0),
; rounded downward: the sine is x or, where the mode rounds the exact x (1 - 2^-54) toward zero, the
; double next to x toward zero (the bits less one); the cosine is 1 or the double below 1. The
; exact values are x - 2^-54 x, within half an ulp of x (a tie to even at a power of two
; gives x), and 1 - x^2, within 2^-54 of 1. The claim is the closed form against SMT-LIB's fma.
; The lemma's definitions are what the vectors check (the closed form's values).
;
; anchor src/sincos/mod.rs: if e < 0x3ff - 27 {
; anchor src/sincos/mod.rs: pub(crate) fn tiny<R: Rounding>(x: f64) -> (f64, f64) {
; anchor src/sincos/mod.rs: let c = if x == 0.0 {
; anchor src/sincos/mod.rs: RoundingMode::Nearest | RoundingMode::Upward => 1.0,
; anchor src/sincos/mod.rs: RoundingMode::Downward | RoundingMode::TowardZero => b(0x3fefffffffffffff),
; anchor src/sincos/mod.rs: if t << 1 == 0 {
; anchor src/sincos/mod.rs: RoundingMode::Nearest => false,
; anchor src/sincos/mod.rs: RoundingMode::Downward => x > 0.0,
; anchor src/sincos/mod.rs: f64::from_bits(t - 1)
(set-logic QF_BVFP)
(declare-const xb (_ BitVec 64))
(define-fun x () Float64 ((_ to_fp 11 53) xb))
(define-fun m54 () Float64 ((_ to_fp 11 53) #xBC90000000000000))
(define-fun one () Float64 ((_ to_fp 11 53) #x3FF0000000000000))
; whether the mode rounds the exact x (1 - 2^-54) toward zero
(define-fun toward_zero () Bool (not (fp.isNegative x)))
(define-fun sine () Float64 (ite (fp.isZero x) x ((_ to_fp 11 53) (ite toward_zero (bvsub xb #x0000000000000001) xb))))
(define-fun cosine () Float64 (ite (fp.isZero x) one ((_ to_fp 11 53) #x3FEFFFFFFFFFFFFF)))
; claim (the definitions above are what the vectors check)
(assert (bvult (bvand xb #x7FF0000000000000) #x3E40000000000000))
(assert (not (and (= sine (ite (fp.isZero x) x (fp.fma RTN x m54 x))) (= cosine (fp.fma RTN x (fp.neg x) one)))))
(check-sat)
