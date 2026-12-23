; decide_exact::<towardzero>, its second half: for every three doubles s, e and eps (their bits sb, eb and epsb) with s and e finite,
; eps >= 0, |e| > eps, and 2 |e| at most the gap between s and its neighbor on e's side, the ball
; [s + e - eps, s + e + eps] lies strictly between the consecutive doubles a < b of which r = s + delta is the one the mode takes.
;
; anchor src/rounding/decide.rs: let s_positive = s > 0.0;
; anchor src/sinpi/mod.rs: let s_positive = s > 0.0;
; anchor src/rounding/decide.rs: let e_positive = e > 0.0;
; anchor src/sinpi/mod.rs: let e_positive = e > 0.0;
; anchor src/rounding/decide.rs: let sign = 2 * i64::from(s_positive) - 1;
; anchor src/sinpi/mod.rs: let sign = 2 * i64::from(s_positive) - 1;
; anchor src/rounding/decide.rs: RoundingMode::TowardZero => -i64::from(s_positive != e_positive),
; anchor src/sinpi/mod.rs: RoundingMode::TowardZero => -i64::from(s_positive != e_positive),
; anchor src/rounding/decide.rs: Some(f64::from_bits(s.to_bits().wrapping_add(delta as u64)))
; anchor src/sinpi/mod.rs: Some(f64::from_bits(s.to_bits().wrapping_add(delta as u64)))
(set-logic QF_BVFP)
(declare-const sb (_ BitVec 64))
(declare-const eb (_ BitVec 64))
(declare-const epsb (_ BitVec 64))
(define-fun s () Float64 ((_ to_fp 11 53) sb))
(define-fun e () Float64 ((_ to_fp 11 53) eb))
(define-fun eps () Float64 ((_ to_fp 11 53) epsb))
(define-fun s_positive () Bool (fp.gt s (_ +zero 11 53)))
(define-fun e_positive () Bool (fp.gt e (_ +zero 11 53)))
(define-fun delta () (_ BitVec 64) (ite (= s_positive e_positive) #x0000000000000000 #xFFFFFFFFFFFFFFFF))
(define-fun rb () (_ BitVec 64) (bvadd sb delta))
(define-fun up_bits ((x (_ BitVec 64))) (_ BitVec 64)
  (ite (= (bvand x #x7FFFFFFFFFFFFFFF) #x0000000000000000) #x0000000000000001
    (ite (= ((_ extract 63 63) x) #b0) (bvadd x #x0000000000000001) (bvsub x #x0000000000000001))))
(define-fun down_bits ((x (_ BitVec 64))) (_ BitVec 64) (bvxor (up_bits (bvxor x #x8000000000000000)) #x8000000000000000))
(define-fun a () Float64 ((_ to_fp 11 53) (ite (= ((_ extract 63 63) rb) #b0) rb (down_bits rb))))
(define-fun b () Float64 ((_ to_fp 11 53) (ite (= ((_ extract 63 63) rb) #b0) (up_bits rb) rb)))
(define-fun F ((x Float64)) (_ FloatingPoint 15 113) ((_ to_fp 15 113) RNE x))
(define-fun zeroF () (_ FloatingPoint 15 113) (_ +zero 15 113))
(define-fun below () (_ FloatingPoint 15 113) (fp.sub RTN (fp.add RTN (fp.sub RTN (F s) (F a)) (F e)) (F eps)))
(define-fun above () (_ FloatingPoint 15 113) (fp.sub RTN (fp.sub RTN (fp.sub RTN (F b) (F s)) (F e)) (F eps)))
(define-fun inside () Bool (and (fp.gt below zeroF) (fp.gt above zeroF)))
; the neighbor of s on e's side, and the bound on |e| (the gap between the two is exact)
(define-fun neighbor () Float64 ((_ to_fp 11 53) (ite e_positive (up_bits sb) (down_bits sb))))
(define-fun two () Float64 ((_ to_fp 11 53) #x4000000000000000))
(define-fun bounded () Bool (fp.leq (fp.mul RNE two (fp.abs e)) (fp.abs (fp.sub RNE neighbor s))))
(define-fun finite () Bool (not (or (fp.isNaN s) (fp.isInfinite s) (fp.isNaN e) (fp.isInfinite e))))
; claim
(assert finite)
(assert (fp.geq eps (_ +zero 11 53)))
(assert (fp.gt (fp.abs e) eps))
(assert bounded)
(assert (not inside))
(check-sat)
