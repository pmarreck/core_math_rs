; The two callers of indices recover the same significand and detect the
; same infinities for every encoding, including subnormals and NaNs.
(set-logic QF_BV)
(declare-const ix (_ BitVec 64))
(define-fun ax () (_ BitVec 64) (bvand ix #x7fffffffffffffff))
(define-fun e () (_ BitVec 32) ((_ extract 31 0) (bvlshr ax (_ bv52 64))))
(define-fun old () (_ BitVec 64) (bvor (bvand ix #x000fffffffffffff) #x0010000000000000))
(define-fun offset () (_ BitVec 64)
  (bvshl ((_ sign_extend 32) (bvsub e #x00000001)) (_ bv52 64)))
(assert (not (and
  (bvule e #x000007ff)
  (= old (bvsub ax offset))
  (=> (= e #x000007ff)
      (= (= (bvshl ix (_ bv12 64)) (_ bv0 64)) (= ax #x7ff0000000000000))))))
(check-sat)
