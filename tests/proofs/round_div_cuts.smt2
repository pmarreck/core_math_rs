; Compare the exact quotient to every finite binary64 magnitude in units
; of 2^E. With numerator n = q*b + r, the magnitude in these units is n/b.
; The lower endpoint q and the upper endpoint q + (r != 0) must give the
; same sets of eligible rounded magnitudes as n/b, down and up respectively.
;
; A comparison point t/d is an integer when its least-bit exponent is at
; least E. Otherwise t is its significand (< 2^53) and d a positive power
; of two. The proof allows *any* positive integer d for these small t.
; This includes subnormals and zero. A missing finite upper bound means
; rounding the magnitude up produces infinity for both quantities.
; anchor src/rounding/divide.rs: let (quotient, remainder) = (numerator / u128::from(mb), numerator % u128::from(mb));
; anchor src/rounding/divide.rs: let m = (quotient << 1) | u128::from(remainder != 0);
; solvers: cvc5 (unbounded integer arithmetic)
(set-logic QF_NIA)
(declare-const n Int)
(declare-const b Int)
(declare-const q Int)
(declare-const r Int)
(declare-const t Int)
(declare-const d Int)
(define-fun hi () Int (ite (= r 0) q (+ q 1)))
(define-fun bracket () Bool
  (and (<= (* q b) n) (< n (* (+ q 1) b)) (= (= (* q b) n) (= r 0))))
(define-fun down () Bool (= (<= (* t b) (* n d)) (<= t (* q d))))
(define-fun up () Bool (= (<= (* n d) (* t b)) (<= (* hi d) t)))
; claim
(assert (> b 0))
(assert (>= q 9444732965739290427392))
(assert (= n (+ (* q b) r)))
(assert (and (>= r 0) (< r b)))
(assert (and (>= t 0) (>= d 1)))
(assert (or (= d 1) (< t 9007199254740992)))
(assert (not (and bracket down up)))
(check-sat)
