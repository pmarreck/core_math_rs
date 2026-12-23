; round_sum_step_towardzero (src/rounding.rs): the code of round_sum::<towardzero> as it is with the branch-free step
; (src/rounding/step.rs), proven to give the IEEE result in the mode for every pair of doubles. It is the
; lemma round_sum_towardzero (whose code states the selection as an ite, and whose claim is that result)
; and step_f64 (the selection of the code is that ite, for every bit pattern), joined by a chain whose
; glue both solvers check: the code below is that lemma's with the selection replaced by the step, the
; conditions up and down (bits 0 and 1 of the step's cb) being the ones the code computes. It leaves the
; operations of the step uninterpreted (they are defined as in step_f64.smt2, which this file must match
; exactly; chain.lua refuses otherwise).
; The sign of a zero result and the sb of a zero: sb is bound for every finite s here, since the step
; adds its step to the bits of s.

; opaque mask plus_minus to_up to_down step_bits
; by round_sum_towardzero ((ab ab) (bb bb))
; by step_f64 ((sb sb) (cb (concat #b00 (concat (ite down_condition #b1 #b0) (ite up_condition #b1 #b0)))))
;
; anchor src/rounding.rs: pub(crate) fn round_sum<R: Rounding>(a: f64, b: f64) -> f64 {
; anchor src/rounding.rs: let s = a + b;
; anchor src/rounding.rs: if !s.is_finite() {
; anchor src/rounding.rs: return if a.is_finite() && b.is_finite() {
; anchor src/rounding.rs: overflow::<R>(s < 0.0)
; anchor src/rounding.rs: if s == 0.0 {
; anchor src/rounding.rs: let (big, small) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
; anchor src/rounding.rs: let e = small - (s - big);
; anchor src/rounding.rs: directed::<R>(s, e)
; anchor src/rounding.rs: let magnitude = if infinity { f64::INFINITY } else { f64::MAX };
; anchor src/rounding.rs: if negative { -magnitude } else { magnitude }
; anchor src/rounding.rs: RoundingMode::TowardZero => (s < 0.0) & (e > 0.0),
; anchor src/rounding.rs: RoundingMode::TowardZero => (s > 0.0) & (e < 0.0),
; anchor src/rounding.rs: RoundingMode::TowardZero => false,
; anchor src/rounding.rs: step(s, up, down)
(set-logic QF_BVFP)
(declare-const ab (_ BitVec 64))
(declare-const bb (_ BitVec 64))
; sb: the bits of s where s is finite (a zero's included: step adds its step to the bits of s)
(declare-const sb (_ BitVec 64))
(define-fun a () Float64 ((_ to_fp 11 53) ab))
(define-fun b () Float64 ((_ to_fp 11 53) bb))
(define-fun finite ((v Float64)) Bool (not (or (fp.isNaN v) (fp.isInfinite v))))
(define-fun add_nearest ((x Float64) (y Float64)) Float64 (fp.add RNE x y))
(define-fun add_towardzero ((x Float64) (y Float64)) Float64 (fp.add RTZ x y))
; plus_minus!(u64, c): +1 for a true c, -1 for a false one
(define-fun plus_minus ((c Bool)) (_ BitVec 64) (bvsub (bvshl (ite c #x0000000000000001 #x0000000000000000) #x0000000000000001) #x0000000000000001))
(define-fun mask ((c Bool)) (_ BitVec 64) (ite c #xFFFFFFFFFFFFFFFF #x0000000000000000))
; to_up and to_down of the code
(define-fun to_up ((x Float64) (xb (_ BitVec 64))) (_ BitVec 64)
  (bvor (bvand (plus_minus (fp.gt x (_ +zero 11 53))) (bvnot (mask (fp.isZero x)))) (bvand (bvsub #x0000000000000001 xb) (mask (fp.isZero x)))))
(define-fun to_down ((x Float64) (xb (_ BitVec 64))) (_ BitVec 64)
  (bvor (bvand (plus_minus (fp.lt x (_ +zero 11 53))) (bvnot (mask (fp.isZero x)))) (bvand (bvsub #x8000000000000001 xb) (mask (fp.isZero x)))))
; the code of step (src/rounding/step.rs), in bits
(define-fun step_bits ((x Float64) (xb (_ BitVec 64)) (u Bool) (d Bool)) (_ BitVec 64)
  (bvadd xb (bvor (bvand (mask u) (to_up x xb)) (bvand (mask (and d (not u))) (to_down x xb)))))
; the conditions of the code: up and down, as in the code
(define-fun up_condition () Bool (let ((s (fp.add RNE a b))) (let ((big (ite (fp.geq (fp.abs a) (fp.abs b)) a b))) (let ((small (ite (fp.geq (fp.abs a) (fp.abs b)) b a))) (let ((e (fp.sub RNE small (fp.sub RNE s big)))) (let ((nextup ((_ to_fp 11 53) (ite (fp.gt s (_ +zero 11 53)) (bvadd sb #x0000000000000001) (bvsub sb #x0000000000000001))))) (let ((nsb (bvxor sb #x8000000000000000))) (let ((nextdown (fp.neg ((_ to_fp 11 53) (ite (fp.gt (fp.neg s) (_ +zero 11 53)) (bvadd nsb #x0000000000000001) (bvsub nsb #x0000000000000001)))))) (and (fp.lt s (_ +zero 11 53)) (fp.gt e (_ +zero 11 53)))))))))))
(define-fun down_condition () Bool (let ((s (fp.add RNE a b))) (let ((big (ite (fp.geq (fp.abs a) (fp.abs b)) a b))) (let ((small (ite (fp.geq (fp.abs a) (fp.abs b)) b a))) (let ((e (fp.sub RNE small (fp.sub RNE s big)))) (let ((nextup ((_ to_fp 11 53) (ite (fp.gt s (_ +zero 11 53)) (bvadd sb #x0000000000000001) (bvsub sb #x0000000000000001))))) (let ((nsb (bvxor sb #x8000000000000000))) (let ((nextdown (fp.neg ((_ to_fp 11 53) (ite (fp.gt (fp.neg s) (_ +zero 11 53)) (bvadd nsb #x0000000000000001) (bvsub nsb #x0000000000000001)))))) (let ((up (and (fp.lt s (_ +zero 11 53)) (fp.gt e (_ +zero 11 53))))) (and (fp.gt s (_ +zero 11 53)) (fp.lt e (_ +zero 11 53))))))))))))
; the code of round_sum::<towardzero> (src/rounding.rs) with step
(define-fun round_sum_step_towardzero ((a Float64) (b Float64) (sb (_ BitVec 64))) Float64
  (let ((s (fp.add RNE a b))) (let ((big (ite (fp.geq (fp.abs a) (fp.abs b)) a b))) (let ((small (ite (fp.geq (fp.abs a) (fp.abs b)) b a))) (let ((e (fp.sub RNE small (fp.sub RNE s big)))) (let ((nextup ((_ to_fp 11 53) (ite (fp.gt s (_ +zero 11 53)) (bvadd sb #x0000000000000001) (bvsub sb #x0000000000000001))))) (let ((nsb (bvxor sb #x8000000000000000))) (let ((nextdown (fp.neg ((_ to_fp 11 53) (ite (fp.gt (fp.neg s) (_ +zero 11 53)) (bvadd nsb #x0000000000000001) (bvsub nsb #x0000000000000001)))))) (let ((up (and (fp.lt s (_ +zero 11 53)) (fp.gt e (_ +zero 11 53))))) (let ((down (and (fp.gt s (_ +zero 11 53)) (fp.lt e (_ +zero 11 53))))) (let ((directed ((_ to_fp 11 53) (step_bits s sb up down)))) (ite (not (not (or (fp.isNaN s) (fp.isInfinite s)))) (ite (and (not (or (fp.isNaN a) (fp.isInfinite a))) (not (or (fp.isNaN b) (fp.isInfinite b)))) (ite (fp.lt s (_ +zero 11 53)) (fp.neg ((_ to_fp 11 53) #x7FEFFFFFFFFFFFFF)) ((_ to_fp 11 53) #x7FEFFFFFFFFFFFFF)) s) (ite (fp.isZero s) s directed)))))))))))))
(define-fun s () Float64 (add_nearest a b))
(define-fun result () Float64 (round_sum_step_towardzero a b sb))
(assert (=> (finite s) (= ((_ to_fp 11 53) sb) s)))
; claim (the definitions above are what the vectors check)
(assert (not (= result (add_towardzero a b))))
(check-sat)

