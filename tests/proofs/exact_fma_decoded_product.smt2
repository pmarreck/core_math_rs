; exact_fma (src/rounding/exact_fma.rs): for every two finite doubles a and b
; (their bits ab and bb), the binary128 product of the values the code reads
; from their bits, (-1)^negative m 2^q, is the binary128 product of a and b.
; A link of exact_fma's proof: its product of the integers m is that of the
; values, which this ties to a and b. Two different-looking products of the
; same operands are what bit-blasting cannot relate, so this follows from
; exact_fma_value.smt2, at a and at b, with the product uninterpreted. This
; file asserts that a and b are finite and the negation of the claim.
;
; opaque mul128
; by exact_fma_value ((xb ab))
; by exact_fma_value ((xb bb))
;
; anchor src/rounding/exact_fma.rs: fn value(x: f64) -> Value {
; anchor src/rounding/exact_fma.rs: let field = (bits >> 52) & 0x7ff;
; anchor src/rounding/exact_fma.rs: let fraction = u128::from(bits & ((1 << 52) - 1));
; anchor src/rounding/exact_fma.rs: let (m, q) = if field == 0 {
; anchor src/rounding/exact_fma.rs: (fraction, -1074)
; anchor src/rounding/exact_fma.rs: (fraction | 1 << 52, field as i32 - 1075)
; anchor src/rounding/exact_fma.rs: negative: bits >> 63 == 1,
(set-logic QF_BVFP)
(declare-const ab (_ BitVec 64))
(declare-const bb (_ BitVec 64))
(define-fun a () Float64 ((_ to_fp 11 53) ab))
(define-fun b () Float64 ((_ to_fp 11 53) bb))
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
(define-fun finite ((v Float64)) Bool (not (or (fp.isNaN v) (fp.isInfinite v))))
; claim
(assert (and (finite a) (finite b)))
(assert (not (= (mul128 (wide a) (wide b)) (mul128 (decoded_of ab) (decoded_of bb)))))
(check-sat)
