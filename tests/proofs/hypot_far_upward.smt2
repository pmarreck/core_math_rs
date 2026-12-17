; hypot's far-argument branch, upward (src/hypot/mod.rs, far): where the exponents of the
; arguments u >= v > 0 differ by more than 27 binades (the C's de > 27 << 52, with a subnormal
; v normalized as the C does), the C's fma(0x1p-27, v, u) rounded upward is the double after u: the
; exact sum is u plus a positive amount below half an ulp of u (0x1p-27 v < 2^-54 u), which
; rounds to u to nearest, down and toward zero, and to the double after u upward (the
; infinity for the largest finite u). For every pair of doubles u and v (their bits ub and vb)
; with u normal (a subnormal u takes the C's as_hypot_denorm, a zero v returns u, an infinity
; or a NaN is handled before). The claim is the closed form against SMT-LIB's fma. The
; lemma's definitions are what the vectors check (the closed form's values).
;
; anchor src/hypot/mod.rs: let nz = ey.leading_zeros();
; anchor src/hypot/mod.rs: ey <<= nz - 11;
; anchor src/hypot/mod.rs: ey &= !0u64 >> 12;
; anchor src/hypot/mod.rs: ey = ey.wrapping_sub(u64::from(nz - 12) << 52);
; anchor src/hypot/mod.rs: if de > (27u64 << 52) {
; anchor src/hypot/mod.rs: pub(crate) fn far<R: Rounding>(u: f64, v: f64) -> f64 {
; anchor src/hypot/mod.rs: RoundingMode::Upward => next_up(u),
; anchor src/hypot/mod.rs: RoundingMode::Downward | RoundingMode::TowardZero => u,
; anchor src/hypot/mod.rs: f64::from_bits(s.to_bits() + 1)
(set-logic QF_BVFP)
(declare-const ub (_ BitVec 64))
(declare-const vb (_ BitVec 64))
(define-fun u () Float64 ((_ to_fp 11 53) ub))
(define-fun v () Float64 ((_ to_fp 11 53) vb))
(define-fun c () Float64 ((_ to_fp 11 53) #x3E40000000000000))
; the number of leading zeros of a 64-bit vector
(define-fun clz ((x (_ BitVec 64))) (_ BitVec 64)
  (ite (= ((_ extract 63 63) x) #b1) #x0000000000000000
  (ite (= ((_ extract 62 62) x) #b1) #x0000000000000001
  (ite (= ((_ extract 61 61) x) #b1) #x0000000000000002
  (ite (= ((_ extract 60 60) x) #b1) #x0000000000000003
  (ite (= ((_ extract 59 59) x) #b1) #x0000000000000004
  (ite (= ((_ extract 58 58) x) #b1) #x0000000000000005
  (ite (= ((_ extract 57 57) x) #b1) #x0000000000000006
  (ite (= ((_ extract 56 56) x) #b1) #x0000000000000007
  (ite (= ((_ extract 55 55) x) #b1) #x0000000000000008
  (ite (= ((_ extract 54 54) x) #b1) #x0000000000000009
  (ite (= ((_ extract 53 53) x) #b1) #x000000000000000a
  (ite (= ((_ extract 52 52) x) #b1) #x000000000000000b
  (ite (= ((_ extract 51 51) x) #b1) #x000000000000000c
  (ite (= ((_ extract 50 50) x) #b1) #x000000000000000d
  (ite (= ((_ extract 49 49) x) #b1) #x000000000000000e
  (ite (= ((_ extract 48 48) x) #b1) #x000000000000000f
  (ite (= ((_ extract 47 47) x) #b1) #x0000000000000010
  (ite (= ((_ extract 46 46) x) #b1) #x0000000000000011
  (ite (= ((_ extract 45 45) x) #b1) #x0000000000000012
  (ite (= ((_ extract 44 44) x) #b1) #x0000000000000013
  (ite (= ((_ extract 43 43) x) #b1) #x0000000000000014
  (ite (= ((_ extract 42 42) x) #b1) #x0000000000000015
  (ite (= ((_ extract 41 41) x) #b1) #x0000000000000016
  (ite (= ((_ extract 40 40) x) #b1) #x0000000000000017
  (ite (= ((_ extract 39 39) x) #b1) #x0000000000000018
  (ite (= ((_ extract 38 38) x) #b1) #x0000000000000019
  (ite (= ((_ extract 37 37) x) #b1) #x000000000000001a
  (ite (= ((_ extract 36 36) x) #b1) #x000000000000001b
  (ite (= ((_ extract 35 35) x) #b1) #x000000000000001c
  (ite (= ((_ extract 34 34) x) #b1) #x000000000000001d
  (ite (= ((_ extract 33 33) x) #b1) #x000000000000001e
  (ite (= ((_ extract 32 32) x) #b1) #x000000000000001f
  (ite (= ((_ extract 31 31) x) #b1) #x0000000000000020
  (ite (= ((_ extract 30 30) x) #b1) #x0000000000000021
  (ite (= ((_ extract 29 29) x) #b1) #x0000000000000022
  (ite (= ((_ extract 28 28) x) #b1) #x0000000000000023
  (ite (= ((_ extract 27 27) x) #b1) #x0000000000000024
  (ite (= ((_ extract 26 26) x) #b1) #x0000000000000025
  (ite (= ((_ extract 25 25) x) #b1) #x0000000000000026
  (ite (= ((_ extract 24 24) x) #b1) #x0000000000000027
  (ite (= ((_ extract 23 23) x) #b1) #x0000000000000028
  (ite (= ((_ extract 22 22) x) #b1) #x0000000000000029
  (ite (= ((_ extract 21 21) x) #b1) #x000000000000002a
  (ite (= ((_ extract 20 20) x) #b1) #x000000000000002b
  (ite (= ((_ extract 19 19) x) #b1) #x000000000000002c
  (ite (= ((_ extract 18 18) x) #b1) #x000000000000002d
  (ite (= ((_ extract 17 17) x) #b1) #x000000000000002e
  (ite (= ((_ extract 16 16) x) #b1) #x000000000000002f
  (ite (= ((_ extract 15 15) x) #b1) #x0000000000000030
  (ite (= ((_ extract 14 14) x) #b1) #x0000000000000031
  (ite (= ((_ extract 13 13) x) #b1) #x0000000000000032
  (ite (= ((_ extract 12 12) x) #b1) #x0000000000000033
  (ite (= ((_ extract 11 11) x) #b1) #x0000000000000034
  (ite (= ((_ extract 10 10) x) #b1) #x0000000000000035
  (ite (= ((_ extract 9 9) x) #b1) #x0000000000000036
  (ite (= ((_ extract 8 8) x) #b1) #x0000000000000037
  (ite (= ((_ extract 7 7) x) #b1) #x0000000000000038
  (ite (= ((_ extract 6 6) x) #b1) #x0000000000000039
  (ite (= ((_ extract 5 5) x) #b1) #x000000000000003a
  (ite (= ((_ extract 4 4) x) #b1) #x000000000000003b
  (ite (= ((_ extract 3 3) x) #b1) #x000000000000003c
  (ite (= ((_ extract 2 2) x) #b1) #x000000000000003d
  (ite (= ((_ extract 1 1) x) #b1) #x000000000000003e
  (ite (= ((_ extract 0 0) x) #b1) #x000000000000003f
  #x0000000000000040
)))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))
(define-fun nz () (_ BitVec 64) (clz vb))
; v's bits with a subnormal normalized: shifted up to the normal significand, and the exponent field
; lowered by nz - 12 (wrapping, as the C's unsigned arithmetic)
(define-fun ynorm () (_ BitVec 64)
  (bvsub (bvand (bvshl vb (bvsub nz #x000000000000000B)) #x000FFFFFFFFFFFFF)
         (bvshl (bvsub nz #x000000000000000C) #x0000000000000034)))
(define-fun yd () (_ BitVec 64) (ite (bvult vb #x0010000000000000) ynorm vb))
(define-fun de () (_ BitVec 64) (bvsub ub yd))
; far(u, v): the double after u (its bits plus one) upward, u otherwise
(define-fun result () Float64 ((_ to_fp 11 53) (bvadd ub #x0000000000000001)))
; claim (the definitions above are what the vectors check)
(assert (bvuge ub #x0010000000000000))
(assert (bvult ub #x7FF0000000000000))
(assert (bvuge vb #x0000000000000001))
(assert (bvult vb #x7FF0000000000000))
(assert (bvuge ub vb))
(assert (bvugt de #x01B0000000000000))
(assert (not (= result (fp.fma RTP c v u))))
(check-sat)
