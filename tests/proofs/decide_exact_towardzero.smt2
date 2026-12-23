; decide_exact::<TowardZero> (src/rounding/decide.rs, src/sinpi/mod.rs): for every three doubles fh, fl and eps
; (their bits fhb, flb and epsb) with eps >= 0, where decide_exact gives Some(r) (|e| > eps, e the tail of
; Fast2Sum(fh, fl) in the order of larger magnitude first = s + e): (1) TwoSum is exact: in binary128 both sums are exact (rounded down and up they
; agree) and equal, or the binary128 sum is inexact and s, e are fh, fl in some order; and (2) the ball
; [s + e - eps, s + e + eps] lies strictly between the consecutive doubles a < b of which r is the one the
; mode takes, checked by bounding (s - a) + e - eps and (b - s) - e - eps below in binary128, rounding down
; (a positive lower bound proves the exact value positive). This file asserts eps >= 0, Some, and the negation of 1 and 2: unsat wanted.
;
; anchor src/rounding/decide.rs: fn decide_exact<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
; anchor src/sinpi/mod.rs: fn decide_exact<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
; anchor src/rounding/decide.rs: let s = fh + fl;
; anchor src/sinpi/mod.rs: let s = fh + fl;
; anchor src/rounding/decide.rs: let (big, small) = if fh.abs() >= fl.abs() {
; anchor src/sinpi/mod.rs: let (big, small) = if fh.abs() >= fl.abs() {
; anchor src/rounding/decide.rs: (fh, fl)
; anchor src/sinpi/mod.rs: (fh, fl)
; anchor src/rounding/decide.rs: (fl, fh)
; anchor src/sinpi/mod.rs: (fl, fh)
; anchor src/rounding/decide.rs: let e = small - (s - big);
; anchor src/sinpi/mod.rs: let e = small - (s - big);
; anchor src/rounding/decide.rs: let decides = e.abs() > eps && s.is_finite();
; anchor src/sinpi/mod.rs: let decides = e.abs() > eps && s.is_finite();
(set-logic QF_BVFP)
(declare-const fhb (_ BitVec 64))
(declare-const flb (_ BitVec 64))
(declare-const epsb (_ BitVec 64))
; sb: the bits of s
(declare-const sb (_ BitVec 64))
; eb: the bits of e
(declare-const eb (_ BitVec 64))
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
(define-fun eps () Float64 ((_ to_fp 11 53) epsb))
(define-fun s () Float64 (fp.add RNE fh fl))
(assert (= ((_ to_fp 11 53) sb) s))
(define-fun big () Float64 (ite (fp.geq (fp.abs fh) (fp.abs fl)) fh fl))
(define-fun small () Float64 (ite (fp.geq (fp.abs fh) (fp.abs fl)) fl fh))
(define-fun e () Float64 (fp.sub RNE small (fp.sub RNE s big)))
(assert (= ((_ to_fp 11 53) eb) e))
(define-fun some () Bool (and (fp.gt (fp.abs e) eps) (not (fp.isInfinite s)) (not (fp.isNaN s))))
(define-fun s_positive () Bool (fp.gt s (_ +zero 11 53)))
(define-fun e_positive () Bool (fp.gt e (_ +zero 11 53)))
(define-fun delta () (_ BitVec 64) (ite (= s_positive e_positive) #x0000000000000000 #xFFFFFFFFFFFFFFFF))
(define-fun rb () (_ BitVec 64) (bvadd sb delta))
(define-fun result () Float64 ((_ to_fp 11 53) rb))
(define-fun up_bits ((x (_ BitVec 64))) (_ BitVec 64)
  (ite (= (bvand x #x7FFFFFFFFFFFFFFF) #x0000000000000000) #x0000000000000001
    (ite (= ((_ extract 63 63) x) #b0) (bvadd x #x0000000000000001) (bvsub x #x0000000000000001))))
(define-fun down_bits ((x (_ BitVec 64))) (_ BitVec 64) (bvxor (up_bits (bvxor x #x8000000000000000)) #x8000000000000000))
(define-fun a () Float64 ((_ to_fp 11 53) (ite (= ((_ extract 63 63) rb) #b0) rb (down_bits rb))))
(define-fun b () Float64 ((_ to_fp 11 53) (ite (= ((_ extract 63 63) rb) #b0) (up_bits rb) rb)))
(define-fun F ((x Float64)) (_ FloatingPoint 15 113) ((_ to_fp 15 113) RNE x))
(define-fun exact ((x Float64) (y Float64)) Bool (fp.eq (fp.add RTN (F x) (F y)) (fp.add RTP (F x) (F y))))
(define-fun twosum () Bool (or
  (and (exact fh fl) (exact s e) (fp.eq (fp.add RTN (F fh) (F fl)) (fp.add RTN (F s) (F e))))
  (and (not (exact fh fl)) (or (and (= s fh) (= e fl)) (and (= s fl) (= e fh))))))
(define-fun zeroF () (_ FloatingPoint 15 113) (_ +zero 15 113))
(define-fun below () (_ FloatingPoint 15 113) (fp.sub RTN (fp.add RTN (fp.sub RTN (F s) (F a)) (F e)) (F eps)))
(define-fun above () (_ FloatingPoint 15 113) (fp.sub RTN (fp.sub RTN (fp.sub RTN (F b) (F s)) (F e)) (F eps)))
(define-fun inside () Bool (and (fp.gt below zeroF) (fp.gt above zeroF)))
; claim
; by decide_tail_exact ((fhb fhb) (flb flb))
; by decide_tail_bounded ((fhb fhb) (flb flb))
; by decide_inside_towardzero ((sb sb) (eb eb) (epsb epsb))
(assert (fp.geq eps (_ +zero 11 53)))
(assert some)
(assert (not (and twosum inside)))
(check-sat)
