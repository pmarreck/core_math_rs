; Guard bridge from round_pair_scaled_fast (src/rounding/scaled_fast.rs) to
; round_pair_scaled (src/rounding/scaled.rs): for every three doubles fh, fl
; and eps (their bits fhb, flb and epsb), whenever round_pair_scaled_fast's
; guard holds (eps >= 2^-69, fh's exponent field in 1010..1042, |fl| < 0x1.fp-19),
; round_pair_scaled's guard holds as well (fh's exponent field >= 54 and
; eps >= 4 ulps of |fl| + half_gap), and the shift bits in all three directed
; modes and the binade base bits match round_pair_scaled bit-for-bit.
;
; anchor src/rounding/scaled_fast.rs: pub(crate) const FAST_MIN_EXP: u32 = 1010;
; anchor src/rounding/scaled_fast.rs: pub(crate) const FAST_EXP_SPAN: u32 = 32;
; anchor src/rounding/scaled_fast.rs: pub(crate) const FAST_FL_BOUND: f64 = f64::from_bits(0x3ecf_0000_0000_0000);
; anchor src/rounding/scaled_fast.rs: pub(crate) const FAST_MIN_EPS: f64 = f64::from_bits(0x3ba0_0000_0000_0000);
; anchor src/rounding/scaled_fast.rs: let top12 = (bits >> 52) as u32;
; anchor src/rounding/scaled_fast.rs: let fh_exp = top12 & 0x7ff;
; anchor src/rounding/scaled_fast.rs: if !(eps >= FAST_MIN_EPS
; anchor src/rounding/scaled_fast.rs: && fh_exp.wrapping_sub(FAST_MIN_EXP) < FAST_EXP_SPAN
; anchor src/rounding/scaled_fast.rs: && fl.abs() < FAST_FL_BOUND)
; anchor src/rounding/scaled_fast.rs: RoundingMode::Upward => fh_exp - 53,
; anchor src/rounding/scaled_fast.rs: RoundingMode::Downward => (top12 | 0x800) - 53,
; anchor src/rounding/scaled_fast.rs: _ => (top12 ^ 0x800) - 53,
; anchor src/rounding/scaled_fast.rs: let shift = f64::from_bits(u64::from(shift_top) << 52);
; anchor src/rounding/scaled_fast.rs: let base = u64::from(top12) << 52;
; anchor src/rounding/scaled.rs: const ULPS: f64 = f64::from_bits(0x3cd0_0000_0000_0000);
; anchor src/rounding/scaled.rs: const MIN_FIELD: u64 = 54 << 52;
; anchor src/rounding/scaled.rs: let half_gap = (bits & EXPONENT).wrapping_sub(53 << 52);
; anchor src/rounding/scaled.rs: let s = fl.abs() + f64::from_bits(half_gap);
; anchor src/rounding/scaled.rs: if !(bits & EXPONENT >= MIN_FIELD && eps >= ULPS * f64::from_bits(s.to_bits() & EXPONENT)) {
; anchor src/rounding/scaled.rs: let base = bits & (SIGN | EXPONENT);
(set-logic QF_BVFP)
(declare-const fhb (_ BitVec 64))
(declare-const flb (_ BitVec 64))
(declare-const epsb (_ BitVec 64))
; sb: the bits of s = |fl| + half_gap
(declare-const sb (_ BitVec 64))
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
(define-fun eps () Float64 ((_ to_fp 11 53) epsb))
; round_pair_scaled_fast's guard, shifts, and base
(define-fun fast_min_eps () Float64 ((_ to_fp 11 53) #x3BA0000000000000))
(define-fun fast_fl_bound () Float64 ((_ to_fp 11 53) #x3ECF000000000000))
(define-fun top12 () (_ BitVec 32) ((_ extract 31 0) (bvlshr fhb #x0000000000000034)))
(define-fun fh_exp () (_ BitVec 32) (bvand top12 #x000007FF))
(define-fun fast_checked () Bool
  (and (fp.geq eps fast_min_eps)
       (bvult (bvsub fh_exp #x000003F2) #x00000020)
       (fp.lt (fp.abs fl) fast_fl_bound)))
(define-fun fast_shift_up () (_ BitVec 64)
  (bvshl ((_ zero_extend 32) (bvsub fh_exp #x00000035)) #x0000000000000034))
(define-fun fast_shift_down () (_ BitVec 64)
  (bvshl ((_ zero_extend 32) (bvsub (bvor top12 #x00000800) #x00000035)) #x0000000000000034))
(define-fun fast_shift_tz () (_ BitVec 64)
  (bvshl ((_ zero_extend 32) (bvsub (bvxor top12 #x00000800) #x00000035)) #x0000000000000034))
(define-fun fast_base () (_ BitVec 64)
  (bvshl ((_ zero_extend 32) top12) #x0000000000000034))
; round_pair_scaled's guard, shifts, and base
(define-fun ulps () Float64 ((_ to_fp 11 53) #x3CD0000000000000))
(define-fun half_gap () (_ BitVec 64) (bvsub (bvand fhb #x7FF0000000000000) #x0350000000000000))
(assert (= ((_ to_fp 11 53) sb) (fp.add RNE (fp.abs fl) ((_ to_fp 11 53) half_gap))))
(define-fun scaled_checked () Bool
  (and (bvuge (bvand fhb #x7FF0000000000000) #x0360000000000000)
       (fp.geq eps (fp.mul RNE ulps ((_ to_fp 11 53) (bvand sb #x7FF0000000000000))))))
(define-fun scaled_shift_down () (_ BitVec 64) (bvor half_gap #x8000000000000000))
(define-fun scaled_shift_tz () (_ BitVec 64) (bvor half_gap (bvand (bvnot fhb) #x8000000000000000)))
(define-fun scaled_base () (_ BitVec 64) (bvand fhb #xFFF0000000000000))
; claim
(assert fast_checked)
(assert (not (and
  scaled_checked
  (= fast_shift_up half_gap)
  (= fast_shift_down scaled_shift_down)
  (= fast_shift_tz scaled_shift_tz)
  (= fast_base scaled_base))))
(check-sat)
