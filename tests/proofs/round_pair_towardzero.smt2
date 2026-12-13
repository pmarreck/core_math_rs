; round_pair::<TowardZero> (src/rounding/biased.rs): for every three doubles fh,
; fl and eps (their bits fhb, flb and epsb), where round_pair gives Some(r),
; the C's test in the mode gives r as well: fh + (fl + eps) and fh + (fl - eps),
; each addition rounded toward zero, are both r. So the port's two additions in
; round-to-nearest stand for the C's test wherever they succeed. This file
; asserts that round_pair gives Some and the negation of the conclusion: the
; solver must answer unsat (Bitwuzla alone, by the line below).
;
; solvers: bitwuzla (cvc5 proves it in 2.5 to 2.8 hours, 2026-12-12, too long for the suite; Bitwuzla takes about 10 minutes)
;
; anchor src/rounding/biased.rs: const MARGIN: f64 = f64::from_bits(0x3f40_0000_0000_0000);
; anchor src/rounding/biased.rs: const HALF_GAP: f64 = f64::from_bits(0x3ca0_0000_0000_0000);
; anchor src/rounding/biased.rs: const MIN_EPS: f64 = f64::from_bits(0x3c10_0000_0000_0000);
; anchor src/rounding/biased.rs: const MAX_SPREAD: f64 = 2.441e-4;
; anchor src/rounding/biased.rs: pub(crate) fn round_pair<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
; anchor src/rounding/biased.rs: if !(eps >= MIN_EPS && fl.abs() + 2.0 * eps < MAX_SPREAD) {
; anchor src/rounding/biased.rs: if !(fh > 1.0 + MARGIN && fh < 2.0 - MARGIN) {
; anchor src/rounding/biased.rs: let widened = eps + 0.25 * eps;
; anchor src/rounding/biased.rs: RoundingMode::Upward => (HALF_GAP + widened, HALF_GAP - widened),
; anchor src/rounding/biased.rs: _ => (widened - HALF_GAP, -HALF_GAP - widened),
; anchor src/rounding/biased.rs: let ub = fh + (fl + high);
; anchor src/rounding/biased.rs: let lb = fh + (fl + low);
; anchor src/rounding/biased.rs: if ub == lb { Some(ub) } else { None }
(set-logic QF_BVFP)
(declare-const fhb (_ BitVec 64))
(declare-const flb (_ BitVec 64))
(declare-const epsb (_ BitVec 64))
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
(define-fun eps () Float64 ((_ to_fp 11 53) epsb))
(define-fun margin () Float64 ((_ to_fp 11 53) #x3F40000000000000))
(define-fun half_gap () Float64 ((_ to_fp 11 53) #x3CA0000000000000))
(define-fun min_eps () Float64 ((_ to_fp 11 53) #x3C10000000000000))
; 2.441e-4 rounded to the nearest double (the vectors at the bound check it)
(define-fun max_spread () Float64 ((_ to_fp 11 53) #x3F2FFEA308AE246B))
(define-fun one () Float64 ((_ to_fp 11 53) #x3FF0000000000000))
(define-fun two () Float64 ((_ to_fp 11 53) #x4000000000000000))
(define-fun quarter () Float64 ((_ to_fp 11 53) #x3FD0000000000000))
; the port, in round-to-nearest
(define-fun checked () Bool
  (and (fp.geq eps min_eps) (fp.lt (fp.add RNE (fp.abs fl) (fp.mul RNE two eps)) max_spread)))
(define-fun inside () Bool (and (fp.gt fh (fp.add RNE one margin)) (fp.lt fh (fp.sub RNE two margin))))
(define-fun widened () Float64 (fp.add RNE eps (fp.mul RNE quarter eps)))
(define-fun high () Float64 (fp.sub RNE widened half_gap))
(define-fun low () Float64 (fp.sub RNE (fp.neg half_gap) widened))
(define-fun ub () Float64 (fp.add RNE fh (fp.add RNE fl high)))
(define-fun lb () Float64 (fp.add RNE fh (fp.add RNE fl low)))
(define-fun some () Bool (and checked inside (fp.eq ub lb)))
; the C's test, in the mode
(define-fun cub () Float64 (fp.add RTZ fh (fp.add RTZ fl eps)))
(define-fun clb () Float64 (fp.add RTZ fh (fp.sub RTZ fl eps)))
; claim (the definitions above are what the vectors check)
(assert some)
(assert (not (and (= cub ub) (= clb ub))))
(check-sat)
