; decide_exact (src/rounding/decide.rs, src/sinpi/mod.rs), a half of its claim that does not depend on the mode: for every two doubles
; fh and fl (their bits fhb and flb), where the tail e of Fast2Sum(fh, fl) in the order of larger magnitude first = s + e is a number other than zero:
; TwoSum is exact: in binary128 both sums are exact (rounded down and up they agree) and equal, or the binary128 sum
; is inexact and s, e are fh, fl in some order.
; This file asserts that e is a number other than zero and the negation of that.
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
; solvers: bitwuzla (cvc5 did not finish any of the eight pieces in 10 minutes (2026-12-13); Bitwuzla proves each piece unsat in 223 to 417 s, and the whole lemma does not finish in either solver in 10 minutes)
(set-logic QF_BVFP)
(declare-const fhb (_ BitVec 64))
(declare-const flb (_ BitVec 64))
; sb, eb: the bits of s and e
(declare-const sb (_ BitVec 64))
(declare-const eb (_ BitVec 64))
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
(define-fun s () Float64 (fp.add RNE fh fl))
(assert (= ((_ to_fp 11 53) sb) s))
(define-fun big () Float64 (ite (fp.geq (fp.abs fh) (fp.abs fl)) fh fl))
(define-fun small () Float64 (ite (fp.geq (fp.abs fh) (fp.abs fl)) fl fh))
(define-fun e () Float64 (fp.sub RNE small (fp.sub RNE s big)))
(assert (= ((_ to_fp 11 53) eb) e))
(define-fun e_positive () Bool (fp.gt e (_ +zero 11 53)))
(define-fun up_bits ((x (_ BitVec 64))) (_ BitVec 64)
  (ite (= (bvand x #x7FFFFFFFFFFFFFFF) #x0000000000000000) #x0000000000000001
    (ite (= ((_ extract 63 63) x) #b0) (bvadd x #x0000000000000001) (bvsub x #x0000000000000001))))
(define-fun down_bits ((x (_ BitVec 64))) (_ BitVec 64) (bvxor (up_bits (bvxor x #x8000000000000000)) #x8000000000000000))
(define-fun F ((x Float64)) (_ FloatingPoint 15 113) ((_ to_fp 15 113) RNE x))
(define-fun exact ((x Float64) (y Float64)) Bool (fp.eq (fp.add RTN (F x) (F y)) (fp.add RTP (F x) (F y))))
(define-fun twosum () Bool (or
  (and (exact fh fl) (exact s e) (fp.eq (fp.add RTN (F fh) (F fl)) (fp.add RTN (F s) (F e))))
  (and (not (exact fh fl)) (or (and (= s fh) (= e fl)) (and (= s fl) (= e fh))))))
(define-fun neighbor () Float64 ((_ to_fp 11 53) (ite e_positive (up_bits sb) (down_bits sb))))
(define-fun two () Float64 ((_ to_fp 11 53) #x4000000000000000))
(define-fun bounded () Bool (fp.leq (fp.mul RNE two (fp.abs e)) (fp.abs (fp.sub RNE neighbor s))))
(define-fun finite () Bool (not (or (fp.isNaN s) (fp.isInfinite s) (fp.isNaN e) (fp.isInfinite e))))
; claim
; piece ge-hp-lp: (and (fp.geq (fp.abs fh) (fp.abs fl)) (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b0))
; piece ge-hp-ln: (and (fp.geq (fp.abs fh) (fp.abs fl)) (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b1))
; piece ge-hn-lp: (and (fp.geq (fp.abs fh) (fp.abs fl)) (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b0))
; piece ge-hn-ln: (and (fp.geq (fp.abs fh) (fp.abs fl)) (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b1))
; piece lt-hp-lp: (and (not (fp.geq (fp.abs fh) (fp.abs fl))) (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b0))
; piece lt-hp-ln: (and (not (fp.geq (fp.abs fh) (fp.abs fl))) (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b1))
; piece lt-hn-lp: (and (not (fp.geq (fp.abs fh) (fp.abs fl))) (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b0))
; piece lt-hn-ln: (and (not (fp.geq (fp.abs fh) (fp.abs fl))) (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b1))
(assert (fp.gt (fp.abs e) (_ +zero 11 53)))
(assert (not (fp.isInfinite s)))
(assert (not (fp.isNaN s)))
(assert (not twosum))
(check-sat)
