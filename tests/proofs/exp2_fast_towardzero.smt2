; exp2_in::<TowardZero> (src/exp2/mod.rs): for every double-double fh + fl (their
; bits fhb and flb), where round_pair::<TowardZero>(fh, fl, PAIR_EPS) gives Some(r),
; the C's own test c_test::<TowardZero>(fh, fl, EPS) gives Some(r) as well, so
; exp2's fast path returns what the C returns (toward zero). The proof is the narrow
; form: it follows from round_pair_towardzero.smt2 at eps = PAIR_EPS alone (round_pair's
; Some(r) is the C's test's at PAIR_EPS), and the solvers do the rest on the
; inputs round_pair accepts: there fh is in (1 + 2^-11, 2 - 2^-11) and |fl| is
; below about 2.441e-4, so the C's test at EPS, smaller than PAIR_EPS, passes
; with the same result. This file states exp2's two calls and round_pair's
; conditions and asserts that round_pair gives Some and the negation of the
; conclusion; the glue of chain.lua must be unsat, in both solvers. The step
; for every pair of doubles (exp2_eps_towardzero.smt2, the fallback: see its header)
; is not used here.
;
; by round_pair_towardzero ((fhb fhb) (flb flb) (epsb pair_epsb))
;
; anchor src/exp2/mod.rs: if let Some(r) = round_pair::<R>(fh, fl, PAIR_EPS) {
; anchor src/exp2/mod.rs: return scale(r, ie);
; anchor src/exp2/mod.rs: let Some(lb) = c_test::<R>(fh, fl, EPS) else {
; anchor src/exp2/mod.rs: scale(lb, ie)
; anchor src/exp2/mod.rs: const EPS: f64 = b(0x3c0fd00000000000);
; anchor src/exp2/mod.rs: const PAIR_EPS: f64 = b(0x3c10000000000000);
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
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
; exp2's PAIR_EPS, what round_pair takes, and EPS, the C's (the swap control replaces this line)
(define-fun pair_epsb () (_ BitVec 64) #x3C10000000000000) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))
(define-fun pair_eps () Float64 ((_ to_fp 11 53) pair_epsb))
; round_pair at PAIR_EPS: round_pair_towardzero.smt2's definitions, its eps named pair_eps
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
  (and (fp.geq pair_eps min_eps) (fp.lt (fp.add RNE (fp.abs fl) (fp.mul RNE two pair_eps)) max_spread)))
(define-fun inside () Bool (and (fp.gt fh (fp.add RNE one margin)) (fp.lt fh (fp.sub RNE two margin))))
(define-fun widened () Float64 (fp.add RNE pair_eps (fp.mul RNE quarter pair_eps)))
(define-fun high () Float64 (fp.sub RNE widened half_gap))
(define-fun low () Float64 (fp.sub RNE (fp.neg half_gap) widened))
(define-fun ub () Float64 (fp.add RNE fh (fp.add RNE fl high)))
(define-fun lb () Float64 (fp.add RNE fh (fp.add RNE fl low)))
(define-fun some () Bool (and checked inside (fp.eq ub lb)))
; the C's test at EPS, in the mode (c_test)
(define-fun c_ub () Float64 (fp.add RTZ fh (fp.add RTZ fl eps)))
(define-fun c_lb () Float64 (fp.add RTZ fh (fp.add RTZ fl (fp.neg eps))))
(define-fun passes_c () Bool (fp.eq c_ub c_lb))
; claim (the definitions above are what the vectors check)
(assert some)
(assert (not (and passes_c (= c_lb ub))))
(check-sat)
