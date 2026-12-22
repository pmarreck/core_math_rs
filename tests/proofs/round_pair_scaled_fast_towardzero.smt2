; round_pair_scaled_fast::<TowardZero> (src/rounding/scaled_fast.rs): for every
; three doubles fh, fl and eps (their bits fhb, flb and epsb), where
; round_pair_scaled_fast gives Some(r), the C's test in the mode gives r as
; well: fh + (fl + eps) and fh + (fl - eps), each addition rounded toward zero,
; are both r. It follows from round_pair_scaled_fast_guard (the fast guard
; implies round_pair_scaled's guard with identical shift and base) and
; round_pair_scaled_towardzero.
;
; by round_pair_scaled_fast_guard ((fhb fhb) (flb flb) (epsb epsb))
; by round_pair_scaled_towardzero ((fhb fhb) (flb flb) (epsb epsb))
;
; anchor src/rounding/scaled_fast.rs: const MANTISSA: u64 = (1 << 52) - 1;
; anchor src/rounding/scaled_fast.rs: pub(crate) const FAST_MIN_EXP: u32 = 1010;
; anchor src/rounding/scaled_fast.rs: pub(crate) const FAST_EXP_SPAN: u32 = 32;
; anchor src/rounding/scaled_fast.rs: pub(crate) const FAST_FL_BOUND: f64 = f64::from_bits(0x3ecf_0000_0000_0000);
; anchor src/rounding/scaled_fast.rs: pub(crate) const FAST_MIN_EPS: f64 = f64::from_bits(0x3ba0_0000_0000_0000);
; anchor src/rounding/scaled_fast.rs: pub(crate) fn round_pair_scaled_fast<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
; anchor src/rounding/scaled_fast.rs: let top12 = (bits >> 52) as u32;
; anchor src/rounding/scaled_fast.rs: let fh_exp = top12 & 0x7ff;
; anchor src/rounding/scaled_fast.rs: if !(eps >= FAST_MIN_EPS
; anchor src/rounding/scaled_fast.rs: && fh_exp.wrapping_sub(FAST_MIN_EXP) < FAST_EXP_SPAN
; anchor src/rounding/scaled_fast.rs: && fl.abs() < FAST_FL_BOUND)
; anchor src/rounding/scaled_fast.rs: _ => (top12 ^ 0x800) - 53,
; anchor src/rounding/scaled_fast.rs: let shift = f64::from_bits(u64::from(shift_top) << 52);
; anchor src/rounding/scaled_fast.rs: let widened = eps + eps;
; anchor src/rounding/scaled_fast.rs: let ub = fh + (fl + (shift + widened));
; anchor src/rounding/scaled_fast.rs: let lb = fh + (fl + (shift - widened));
; anchor src/rounding/scaled_fast.rs: let base = u64::from(top12) << 52;
; anchor src/rounding/scaled_fast.rs: let field = ub.to_bits().wrapping_sub(base).wrapping_sub(1);
; anchor src/rounding/scaled_fast.rs: if ub == lb && field < MANTISSA {
(set-logic QF_BVFP)
(declare-const fhb (_ BitVec 64))
(declare-const flb (_ BitVec 64))
(declare-const epsb (_ BitVec 64))
; ubb: the bits of ub
(declare-const ubb (_ BitVec 64))
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
(define-fun eps () Float64 ((_ to_fp 11 53) epsb))
(define-fun fast_min_eps () Float64 ((_ to_fp 11 53) #x3BA0000000000000))
(define-fun fast_fl_bound () Float64 ((_ to_fp 11 53) #x3ECF000000000000))
(define-fun top12 () (_ BitVec 32) ((_ extract 31 0) (bvlshr fhb #x0000000000000034)))
(define-fun fh_exp () (_ BitVec 32) (bvand top12 #x000007FF))
(define-fun checked () Bool
  (and (fp.geq eps fast_min_eps)
       (bvult (bvsub fh_exp #x000003F2) #x00000020)
       (fp.lt (fp.abs fl) fast_fl_bound)))
(define-fun half_gap () (_ BitVec 64) (bvsub (bvand fhb #x7FF0000000000000) #x0350000000000000))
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
(assert some)
(assert (not (and (= cub ub) (= clb ub))))
(check-sat)
