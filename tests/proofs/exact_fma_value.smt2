; value (src/rounding/exact_fma.rs): for every finite double x (its bits xb),
; the sign, m and q the code reads from its bits give it exactly:
; (-1)^negative m 2^q, computed in binary128, is x. A link of exact_fma's
; proof (exact_fma_decoded_product.smt2 follows from it). This file asserts
; that x is finite and the negation of the claim: both solvers must answer
; unsat.
;
; anchor src/rounding/exact_fma.rs: fn value(x: f64) -> Value {
; anchor src/rounding/exact_fma.rs: let field = (bits >> 52) & 0x7ff;
; anchor src/rounding/exact_fma.rs: let fraction = u128::from(bits & ((1 << 52) - 1));
; anchor src/rounding/exact_fma.rs: let (m, q) = if field == 0 {
; anchor src/rounding/exact_fma.rs: (fraction, -1074)
; anchor src/rounding/exact_fma.rs: (fraction | 1 << 52, field as i32 - 1075)
; anchor src/rounding/exact_fma.rs: negative: bits >> 63 == 1,
(set-logic QF_BVFP)
(declare-const xb (_ BitVec 64))
(define-fun x () Float64 ((_ to_fp 11 53) xb))
(define-fun mul128 ((x (_ FloatingPoint 15 113)) (y (_ FloatingPoint 15 113))) (_ FloatingPoint 15 113) (fp.mul RNE x y))
(define-fun wide ((v Float64)) (_ FloatingPoint 15 113) ((_ to_fp 15 113) RNE v))
; value(x): the fields of the bits, as the code reads them
(define-fun field_of ((bits (_ BitVec 64))) (_ BitVec 64) (bvand (bvlshr bits #x0000000000000034) #x00000000000007FF))
(define-fun fraction_of ((bits (_ BitVec 64))) (_ BitVec 128) ((_ zero_extend 64) (bvand bits #x000FFFFFFFFFFFFF)))
(define-fun m_of ((bits (_ BitVec 64))) (_ BitVec 128)
  (ite (= (field_of bits) #x0000000000000000) (fraction_of bits) (bvor (fraction_of bits) (bvshl (_ bv1 128) (_ bv52 128)))))
; field as i32 - 1075: the low 32 bits of the field, less 1075
(define-fun q_of ((bits (_ BitVec 64))) (_ BitVec 32)
  (ite (= (field_of bits) #x0000000000000000) (bvneg (_ bv1074 32)) (bvsub ((_ extract 31 0) (field_of bits)) (_ bv1075 32))))
(define-fun negative_of ((bits (_ BitVec 64))) Bool (= (bvlshr bits #x000000000000003F) #x0000000000000001))
; (-1)^negative m 2^q in binary128: m converted (exact, m < 2^53), times 2^q
; (a normal binary128: q + 16383 >= 1), exact
(define-fun two ((e (_ BitVec 32))) (_ FloatingPoint 15 113)
  ((_ to_fp 15 113) (concat #b0 ((_ extract 14 0) (bvadd e (_ bv16383 32))) (_ bv0 112))))
(define-fun decoded_of ((bits (_ BitVec 64))) (_ FloatingPoint 15 113)
  (let ((v (mul128 ((_ to_fp_unsigned 15 113) RNE (m_of bits)) (two (q_of bits))))) (ite (negative_of bits) (fp.neg v) v)))
; claim
(assert (not (or (fp.isNaN x) (fp.isInfinite x))))
(assert (not (= (wide x) (decoded_of xb))))
(check-sat)
