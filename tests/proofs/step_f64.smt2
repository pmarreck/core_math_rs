; step (src/rounding/step.rs): for every double s (its bits sb) and every pair of
; conditions up and down (the bits 0 and 1 of cb), the bits of the result of the
; branch-free step are those of the code it replaced in directed, round_product
; and to_f32's counterpart (`if up { next_up(s) } else if down { next_down(s) }
; else { s }` of src/rounding.rs), for every bit pattern: the zeros, the
; subnormals, the infinities and the NaNs included. The sum's and the
; product's lemmas (round_sum_*.smt2, round_product_*.smt2) state that
; selection as the term (ite up nextup (ite down nextdown s)), which this lemma's
; spec is. This file states the code and asserts the negation of the claim: both
; solvers must answer unsat.
;
; anchor src/rounding/step.rs: fn to_up(s: f64) -> u64 {
; anchor src/rounding/step.rs: let step = plus_minus!(u64, s > 0.0);
; anchor src/rounding/step.rs: let zero = u64::from(s == 0.0).wrapping_neg();
; anchor src/rounding/step.rs: step & !zero | 1u64.wrapping_sub(bits) & zero
; anchor src/rounding/step.rs: fn to_down(s: f64) -> u64 {
; anchor src/rounding/step.rs: let step = plus_minus!(u64, s < 0.0);
; anchor src/rounding/step.rs: step & !zero | (1u64 << 63 | 1).wrapping_sub(bits) & zero
; anchor src/rounding/step.rs: pub(crate) fn step(s: f64, up: bool, down: bool) -> f64 {
; anchor src/rounding/step.rs: let up_step = u64::from(up).wrapping_neg() & to_up(s);
; anchor src/rounding/step.rs: let down_step = u64::from(down & !up).wrapping_neg() & to_down(s);
; anchor src/rounding/step.rs: f64::from_bits(s.to_bits().wrapping_add(up_step | down_step))
; anchor src/rounding/step.rs: <$t>::from($c).wrapping_shl(1).wrapping_sub(1)
; anchor src/rounding.rs: f64::from_bits(s.to_bits() + 1)
; anchor src/rounding.rs: f64::from_bits(s.to_bits() - 1)
; anchor src/rounding.rs: -next_up(-s)
(set-logic QF_BVFP)
(declare-const sb (_ BitVec 64))
; cb: the conditions, up in bit 0 and down in bit 1
(declare-const cb (_ BitVec 4))
(define-fun s () Float64 ((_ to_fp 11 53) sb))
(define-fun up () Bool (= ((_ extract 0 0) cb) #b1))
(define-fun down () Bool (= ((_ extract 1 1) cb) #b1))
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
; the code step replaced: next_up and next_down of src/rounding.rs, in bits
(define-fun next_up_bits ((x Float64) (xb (_ BitVec 64))) (_ BitVec 64)
  (ite (fp.isZero x) #x0000000000000001 (ite (fp.gt x (_ +zero 11 53)) (bvadd xb #x0000000000000001) (bvsub xb #x0000000000000001))))
(define-fun next_down_bits ((x Float64) (xb (_ BitVec 64))) (_ BitVec 64)
  (bvxor #x8000000000000000 (next_up_bits (fp.neg x) (bvxor xb #x8000000000000000))))
(define-fun spec_bits ((x Float64) (xb (_ BitVec 64)) (u Bool) (d Bool)) (_ BitVec 64)
  (ite u (next_up_bits x xb) (ite d (next_down_bits x xb) xb)))
(define-fun result_bits () (_ BitVec 64) (step_bits s sb up down))
(define-fun result () Float64 ((_ to_fp 11 53) result_bits))
; claim (the definitions above are what the vectors check)
(assert (not (= result_bits (spec_bits s sb up down))))
(check-sat)
