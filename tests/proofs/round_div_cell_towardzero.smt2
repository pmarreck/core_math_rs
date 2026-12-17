; The cell of a quotient (TowardZero): divide_exactly gives round_scaled the value
; m 2^e = (q + sticky/2) 2^E, with m = 2 q + sticky, e = E - 1, q the integer
; quotient of the division (2^73 <= q < 2^127) and sticky one when its
; remainder r is not zero. The exact quotient lies in the cell [q, q + 1) 2^E,
; at q 2^E when r = 0, and no double lies strictly inside the cell (the doubles
; there are multiples of 2^(E + 21)). So the directed rounding of the quotient
; is that of the cell's lower end q 2^E, or, for a magnitude rounded up from a
; quotient that is not exact, of its upper end (q + 1) 2^E. This lemma is the
; part of that argument over the exact values: round_scaled's rounding of
; (q + sticky/2) 2^E (as the specification states it, rscaled) equals the
; rounding of that end (rcell), for every q and r in the range and every E.
; That the quotient is in the cell (q mb <= N < (q + 1) mb) is the division's
; defining property, and its link to the IEEE division is the one step the
; solvers do not reach (docs/plan_context/proofs.md).
;
; solvers: cvc5 (Bitwuzla has no floating-point format of 129 bits of precision)
(set-logic QF_BVFP)
(declare-const nb (_ BitVec 4))
(declare-const q (_ BitVec 128))
(declare-const r (_ BitVec 128))
(declare-const E (_ BitVec 64))
(define-fun rscaled ((sn Bool) (sm (_ BitVec 128)) (se (_ BitVec 64))) Float64
  (let ((v (fp.mul RNE ((_ to_fp_unsigned 15 129) RNE sm) (fp #b0 ((_ extract 14 0) (bvadd se (_ bv16383 64))) (_ bv0 128)))))
    ((_ to_fp 11 53) RTZ (ite sn (fp.neg v) v))))
(define-fun rcell ((cn Bool) (cq (_ BitVec 128)) (cr (_ BitVec 128)) (cE (_ BitVec 64))) Float64
  (let ((units (ite (and false (distinct cr (_ bv0 128))) (bvadd cq (_ bv1 128)) cq)))
    (let ((v (fp.mul RNE ((_ to_fp_unsigned 15 129) RNE units) (fp #b0 ((_ extract 14 0) (bvadd cE (_ bv16383 64))) (_ bv0 128)))))
      ((_ to_fp 11 53) RTZ (ite cn (fp.neg v) v)))))
(define-fun negative () Bool (= ((_ extract 0 0) nb) #b1))
(define-fun sticky () (_ BitVec 128) (ite (= r (_ bv0 128)) (_ bv0 128) (_ bv1 128)))
(define-fun m () (_ BitVec 128) (bvor (bvshl q (_ bv1 128)) sticky))
(define-fun e () (_ BitVec 64) (bvsub E (_ bv1 64)))
; claim (the definitions above are what the vectors check)
(assert (bvuge q (bvshl (_ bv1 128) (_ bv73 128))))
(assert (bvult q (bvshl (_ bv1 128) (_ bv127 128))))
(assert (bvsge e (bvneg (_ bv2300 64))))
(assert (bvsle e (_ bv2200 64)))
(assert (not (= (rscaled negative m e) (rcell negative q r E))))
(check-sat)
