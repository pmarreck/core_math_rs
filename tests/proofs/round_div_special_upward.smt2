; The operands of round_div that are not finite and nonzero (round_div,
; src/rounding/divide.rs): a NaN, an infinity or a zero. The code returns the
; division to nearest, `a / b`, and the specification is the division in the
; mode; they are the same for these operands, since the result (a NaN, an
; infinity, or a zero of the sign of the quotient) is exact. This file asserts
; the negation of the claim: both solvers must answer unsat.
(set-logic QF_BVFP)
(declare-const ab (_ BitVec 64))
(declare-const bb (_ BitVec 64))
(define-fun a () Float64 ((_ to_fp 11 53) ab))
(define-fun b () Float64 ((_ to_fp 11 53) bb))
(define-fun divrne ((x Float64) (y Float64)) Float64 (fp.div RNE x y))
(define-fun divrm ((x Float64) (y Float64)) Float64 (fp.div RTP x y))
(define-fun special () Bool
  (or (fp.isNaN a) (fp.isInfinite a) (fp.isNaN b) (fp.isInfinite b) (fp.isZero a) (fp.isZero b)))
; claim (the definitions above are what the vectors check)
(assert special)
(assert (not (= (divrne a b) (divrm a b))))
(check-sat)
