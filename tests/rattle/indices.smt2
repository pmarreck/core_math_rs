; Equality of the old Rust mask arithmetic and the Rattle pilot, for every
; i32 bit pattern. The casts to usize preserve all five nonnegative outputs.
(set-logic QF_BV)
(declare-const s (_ BitVec 32))
(define-fun low () (_ BitVec 32) (bvand s #x000003ff))
(define-fun it () (_ BitVec 32) (bvneg (bvand (bvashr s #x0000000a) #x00000001)))
(define-fun old () (_ BitVec 32)
  (bvsub (bvsub (bvand (bvnot it) low) (bvshl it #x0000000a)) (bvand it low)))
(define-fun coarse () (_ BitVec 32) (bvashr old #x00000005))
(define-fun sign ((x (_ BitVec 32))) (_ BitVec 32) (bvand (bvashr x #x0000000b) #x00000001))

(define-fun phase () (_ BitVec 32) (bvurem s (_ bv4096 32)))
(define-fun t () (_ BitVec 32) (bvurem s (_ bv2048 32)))
(define-fun j () (_ BitVec 32) (ite (bvult t (_ bv1024 32)) t (bvsub (_ bv2048 32) t)))
(define-fun i () (_ BitVec 32) (bvudiv j (_ bv32 32)))
(assert (not (and
  (= coarse i)
  (= (bvsub #x00000020 coarse) (bvsub (_ bv32 32) i))
  (= (bvand old #x0000001f) (bvurem j (_ bv32 32)))
  (= (sign s) (bvudiv phase (_ bv2048 32)))
  (= (sign (bvadd s #x00000400)) (bvurem (bvudiv (bvadd phase (_ bv1024 32)) (_ bv2048 32)) (_ bv2 32)))
  (bvule i (_ bv32 32)))))
(check-sat)
