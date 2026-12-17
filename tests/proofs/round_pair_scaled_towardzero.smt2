; round_pair_scaled::<TowardZero> (src/rounding/scaled.rs): for every three doubles
; fh, fl and eps (their bits fhb, flb and epsb), where round_pair_scaled gives
; Some(r), the C's test in the mode gives r as well: fh + (fl + eps) and
; fh + (fl - eps), each addition rounded toward zero, are both r. This file asserts
; that round_pair_scaled gives Some and the negation of the conclusion: the
; solver must answer unsat, in four pieces (the signs of fh and fl), each a
; query of its own (lemma.sh). The interval is widened to 2 eps (eps + eps)
; and eps is checked at 4 units in the last place of |fl| + the half gap.
;
; solvers: bitwuzla (cvc5 did not finish the whole lemma in 6.5 hours (2026-12-13); Bitwuzla proves the whole lemma unsat in 4722 s (2026-12-13), and here each of the four pieces)
;
; anchor src/rounding/scaled.rs: const EXPONENT: u64 = 0x7ff << 52;
; anchor src/rounding/scaled.rs: const MANTISSA: u64 = (1 << 52) - 1;
; anchor src/rounding/scaled.rs: const ULPS: f64 = f64::from_bits(0x3cd0_0000_0000_0000);
; anchor src/rounding/scaled.rs: const MIN_FIELD: u64 = 54 << 52;
; anchor src/rounding/scaled.rs: pub(crate) fn round_pair_scaled<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
; anchor src/rounding/scaled.rs: let half_gap = (bits & EXPONENT).wrapping_sub(53 << 52);
; anchor src/rounding/scaled.rs: let s = fl.abs() + f64::from_bits(half_gap);
; anchor src/rounding/scaled.rs: if !(bits & EXPONENT >= MIN_FIELD && eps >= ULPS * f64::from_bits(s.to_bits() & EXPONENT)) {
; anchor src/rounding/scaled.rs: _ => f64::from_bits(half_gap | (!bits & SIGN)),
; anchor src/rounding/scaled.rs: let widened = eps + eps;
; anchor src/rounding/scaled.rs: let ub = fh + (fl + (shift + widened));
; anchor src/rounding/scaled.rs: let lb = fh + (fl + (shift - widened));
; anchor src/rounding/scaled.rs: let base = bits & (SIGN | EXPONENT);
; anchor src/rounding/scaled.rs: let field = ub.to_bits().wrapping_sub(base).wrapping_sub(1);
; anchor src/rounding/scaled.rs: if ub == lb && field < MANTISSA {
(set-logic QF_BVFP)
(declare-const fhb (_ BitVec 64))
(declare-const flb (_ BitVec 64))
(declare-const epsb (_ BitVec 64))
; sb: the bits of s; ubb: the bits of ub
(declare-const sb (_ BitVec 64))
(declare-const ubb (_ BitVec 64))
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
(define-fun eps () Float64 ((_ to_fp 11 53) epsb))
(define-fun ulps () Float64 ((_ to_fp 11 53) #x3CD0000000000000))
(define-fun half_gap () (_ BitVec 64) (bvsub (bvand fhb #x7FF0000000000000) #x0350000000000000))
(assert (= ((_ to_fp 11 53) sb) (fp.add RNE (fp.abs fl) ((_ to_fp 11 53) half_gap))))
(define-fun checked () Bool
  (and (bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)
       (fp.geq eps (fp.mul RNE ulps ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))))
(define-fun shift () Float64 ((_ to_fp 11 53) (bvor half_gap (bvand (bvnot fhb) #x8000000000000000))))
(define-fun widened () Float64 (fp.add RNE eps eps))
(define-fun ub () Float64 (fp.add RNE fh (fp.add RNE fl (fp.add RNE shift widened))))
(define-fun lb () Float64 (fp.add RNE fh (fp.add RNE fl (fp.sub RNE shift widened))))
(assert (= ((_ to_fp 11 53) ubb) ub))
(define-fun base () (_ BitVec 64) (bvand fhb #xFFF0000000000000))
(define-fun field () (_ BitVec 64) (bvsub (bvsub ubb base) #x0000000000000001))
(define-fun some () Bool (and checked (fp.eq ub lb) (bvult field #x000FFFFFFFFFFFFF)))
; the C's test, in the mode
(define-fun cub () Float64 (fp.add RTZ fh (fp.add RTZ fl eps)))
(define-fun clb () Float64 (fp.add RTZ fh (fp.sub RTZ fl eps)))
; claim (the definitions above are what the vectors check)
; piece hp-lp: (and (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b0))
; piece hp-ln: (and (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b1))
; piece hn-lp: (and (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b0))
; piece hn-ln: (and (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b1))
(assert some)
(assert (not (and (= cub ub) (= clb ub))))
(check-sat)
