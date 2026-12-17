; sinpi's scaled_test::<TowardZero> with round_pair_scaled's check (src/sinpi/mod.rs): for every three doubles
; fh, fl and eps (their bits fhb, flb and epsb), where scaled_test gives Some(r), the C's test in the mode
; gives r as well: fh + (fl + eps) and fh + (fl - eps), each addition rounded toward zero, are both r.
; This file asserts that the check passes, that scaled_test gives Some and the negation of the conclusion,
; in four pieces (the signs of fh and fl), each a query of its own (lemma.sh). The ends of the interval
; are fma(+-eps, 2, shift), and eps is checked at 4 units in the last place of |fl| + the half gap.
;
; solvers: bitwuzla (cvc5 did not finish the whole lemma in 6.5 hours (2026-12-13); Bitwuzla proves the whole lemma unsat in 4474 s (2026-12-13), and here each of the four pieces)
;
; anchor src/sinpi/mod.rs: fn scaled_test<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
; anchor src/sinpi/mod.rs: let half_gap = (bits & EXPONENT).wrapping_sub(53 << 52);
; anchor src/sinpi/mod.rs: let s = fl.abs() + f64::from_bits(half_gap);
; anchor src/sinpi/mod.rs: if !(bits & EXPONENT >= MIN_FIELD && eps >= ULPS * f64::from_bits(s.to_bits() & EXPONENT)) {
; anchor src/sinpi/mod.rs: _ => f64::from_bits(half_gap | (!bits & SIGN)),
; anchor src/sinpi/mod.rs: let w = b(0x4000000000000000); // 2
; anchor src/sinpi/mod.rs: let ub = fh + (fl + fma(eps, w, shift));
; anchor src/sinpi/mod.rs: let lb = fh + (fl + fma(-eps, w, shift));
; anchor src/sinpi/mod.rs: let base = bits & (SIGN | EXPONENT);
; anchor src/sinpi/mod.rs: let field = ub.to_bits().wrapping_sub(base).wrapping_sub(1);
; anchor src/sinpi/mod.rs: if ub == lb && field < MANTISSA {
; anchor src/rounding/scaled.rs: const ULPS: f64 = f64::from_bits(0x3cd0_0000_0000_0000);
; anchor src/rounding/scaled.rs: const MIN_FIELD: u64 = 54 << 52;
(set-logic QF_BVFP)
(declare-const fhb (_ BitVec 64))
(declare-const flb (_ BitVec 64))
(declare-const epsb (_ BitVec 64))
(declare-const ubb (_ BitVec 64))
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
(define-fun eps () Float64 ((_ to_fp 11 53) epsb))
(define-fun w () Float64 ((_ to_fp 11 53) #x4000000000000000))
(define-fun half_gap () (_ BitVec 64) (bvsub (bvand fhb #x7FF0000000000000) #x0350000000000000))
(declare-const sb (_ BitVec 64))
(assert (= ((_ to_fp 11 53) sb) (fp.add RNE (fp.abs fl) ((_ to_fp 11 53) half_gap))))
(define-fun checked () Bool
  (and (bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)
       (fp.geq eps (fp.mul RNE ((_ to_fp 11 53) #x3CD0000000000000) ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))))
(define-fun shift () Float64 ((_ to_fp 11 53) (bvor half_gap (bvand (bvnot fhb) #x8000000000000000))))
(define-fun ub () Float64 (fp.add RNE fh (fp.add RNE fl (fp.fma RNE eps w shift))))
(define-fun lb () Float64 (fp.add RNE fh (fp.add RNE fl (fp.fma RNE (fp.neg eps) w shift))))
(assert (= ((_ to_fp 11 53) ubb) ub))
(define-fun base () (_ BitVec 64) (bvand fhb #xFFF0000000000000))
(define-fun field () (_ BitVec 64) (bvsub (bvsub ubb base) #x0000000000000001))
(define-fun some () Bool (and (fp.eq ub lb) (bvult field #x000FFFFFFFFFFFFF)))
; whether the code gives Some: its check passed and the sums agree in the binade (the vectors' term)
(define-fun gives () Bool (and checked some))
(define-fun cub () Float64 (fp.add RTZ fh (fp.add RTZ fl eps)))
(define-fun clb () Float64 (fp.add RTZ fh (fp.sub RTZ fl eps)))
; claim
; piece hp-lp: (and (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b0))
; piece hp-ln: (and (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b1))
; piece hn-lp: (and (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b0))
; piece hn-ln: (and (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b1))
(assert checked)
(assert some)
(assert (not (and (= cub ub) (= clb ub))))
(check-sat)
