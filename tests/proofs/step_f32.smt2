; step32 (src/rounding/step.rs): for every float s (its bits sb) and every pair of
; conditions up and down (the bits 0 and 1 of cb), the bits of the result of the
; branch-free step are those of the code it replaced in to_f32 (`if up {
; next_up32(s) } else if down { next_down32(s) } else { s }`, the float
; counterparts of next_up and next_down of src/rounding.rs: a zero goes to the
; least subnormal, a positive number up by one in the bits, any other down by
; one, and next_down32(s) is -next_up32(-s)), for every bit pattern, NaNs and
; infinities included. The result is given as the double it widens to, so
; that the vectors read it in the format of the other lemmas. This file states
; the code and asserts the negation of the claim: both solvers must answer
; unsat.
;
; anchor src/rounding/step.rs: fn to_up32(s: f32) -> u32 {
; anchor src/rounding/step.rs: let step = plus_minus!(u32, s > 0.0);
; anchor src/rounding/step.rs: let zero = u32::from(s == 0.0).wrapping_neg();
; anchor src/rounding/step.rs: step & !zero | 1u32.wrapping_sub(bits) & zero
; anchor src/rounding/step.rs: fn to_down32(s: f32) -> u32 {
; anchor src/rounding/step.rs: let step = plus_minus!(u32, s < 0.0);
; anchor src/rounding/step.rs: step & !zero | (1u32 << 31 | 1).wrapping_sub(bits) & zero
; anchor src/rounding/step.rs: pub(crate) fn step32(s: f32, up: bool, down: bool) -> f32 {
; anchor src/rounding/step.rs: let up_step = u32::from(up).wrapping_neg() & to_up32(s);
; anchor src/rounding/step.rs: let down_step = u32::from(down & !up).wrapping_neg() & to_down32(s);
; anchor src/rounding/step.rs: f32::from_bits(s.to_bits().wrapping_add(up_step | down_step))
; anchor src/rounding/step.rs: <$t>::from($c).wrapping_shl(1).wrapping_sub(1)
(set-logic QF_BVFP)
(declare-const sb (_ BitVec 32))
; cb: the conditions, up in bit 0 and down in bit 1
(declare-const cb (_ BitVec 4))
(define-fun s () Float32 ((_ to_fp 8 24) sb))
(define-fun up () Bool (= ((_ extract 0 0) cb) #b1))
(define-fun down () Bool (= ((_ extract 1 1) cb) #b1))
; plus_minus!(u32, c): +1 for a true c, -1 for a false one
(define-fun plus_minus ((c Bool)) (_ BitVec 32) (bvsub (bvshl (ite c #x00000001 #x00000000) #x00000001) #x00000001))
(define-fun mask ((c Bool)) (_ BitVec 32) (ite c #xFFFFFFFF #x00000000))
; to_up32 and to_down32 of the code
(define-fun to_up ((x Float32) (xb (_ BitVec 32))) (_ BitVec 32)
  (bvor (bvand (plus_minus (fp.gt x (_ +zero 8 24))) (bvnot (mask (fp.isZero x)))) (bvand (bvsub #x00000001 xb) (mask (fp.isZero x)))))
(define-fun to_down ((x Float32) (xb (_ BitVec 32))) (_ BitVec 32)
  (bvor (bvand (plus_minus (fp.lt x (_ +zero 8 24))) (bvnot (mask (fp.isZero x)))) (bvand (bvsub #x80000001 xb) (mask (fp.isZero x)))))
; the code of step32 (src/rounding/step.rs), in bits
(define-fun step_bits ((x Float32) (xb (_ BitVec 32)) (u Bool) (d Bool)) (_ BitVec 32)
  (bvadd xb (bvor (bvand (mask u) (to_up x xb)) (bvand (mask (and d (not u))) (to_down x xb)))))
; the code step32 replaced, in bits
(define-fun next_up_bits ((x Float32) (xb (_ BitVec 32))) (_ BitVec 32)
  (ite (fp.isZero x) #x00000001 (ite (fp.gt x (_ +zero 8 24)) (bvadd xb #x00000001) (bvsub xb #x00000001))))
(define-fun next_down_bits ((x Float32) (xb (_ BitVec 32))) (_ BitVec 32)
  (bvxor #x80000000 (next_up_bits (fp.neg x) (bvxor xb #x80000000))))
(define-fun spec_bits ((x Float32) (xb (_ BitVec 32)) (u Bool) (d Bool)) (_ BitVec 32)
  (ite u (next_up_bits x xb) (ite d (next_down_bits x xb) xb)))
(define-fun result_bits () (_ BitVec 32) (step_bits s sb up down))
; the result as the double it widens to (exact)
(define-fun result () Float64 ((_ to_fp 11 53) RNE ((_ to_fp 8 24) result_bits)))
; claim (the definitions above are what the vectors check)
(assert (not (= result_bits (spec_bits s sb up down))))
(check-sat)
