; divide_exactly's call of round_scaled (src/rounding/divide.rs): for every pair
; of finite nonzero doubles (their bits ab and bb) and the quotient q and
; remainder r of the division the code makes, q lies in [2^73, 2^127) (so
; m = 2 q + sticky is a nonzero u128 whose top bit is at least 74 places above
; the sticky bit, and the shift `quotient << 1` loses nothing) and the exponent
; e = ea - shift - 63 - 1 - eb lies in [-2300, 2200], the range round_scaled's
; lemmas are stated for. The quotient and remainder are modeled by their
; defining property, numerator = q mb + r with r < mb (the product in 192 bits,
; where it cannot wrap): the code's `/` and `%` on u128 are Rust's quotient and
; remainder, which satisfy it, and it determines q and r. The product is the
; function prod (opaque in the chains that use this lemma). This file asserts
; the negation of the claim: both solvers must answer unsat.
;
; anchor src/rounding/divide.rs: let bits = x.to_bits();
; anchor src/rounding/divide.rs: let field = ((bits >> 52) & 0x7ff) as i64;
; anchor src/rounding/divide.rs: let mantissa = bits & ((1 << 52) - 1);
; anchor src/rounding/divide.rs: (mantissa, -1074)
; anchor src/rounding/divide.rs: (mantissa | 1 << 52, field - 1075)
; anchor src/rounding/divide.rs: let shift = i64::from(ma.leading_zeros());
; anchor src/rounding/divide.rs: let numerator = u128::from(ma << shift) << 63;
; anchor src/rounding/divide.rs: let (quotient, remainder) = (numerator / u128::from(mb), numerator % u128::from(mb));
; anchor src/rounding/divide.rs: let m = (quotient << 1) | u128::from(remainder != 0);
; anchor src/rounding/divide.rs: round_scaled::<R>(negative, m, ea - shift - 63 - 1 - eb).0
(set-logic QF_BV)
(declare-const ab (_ BitVec 64))
(declare-const bb (_ BitVec 64))
(declare-const q (_ BitVec 128))
(declare-const r (_ BitVec 128))
(define-fun clzy1 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 32) x) (_ bv0 32)) (bvshl x (_ bv32 64)) x))
(define-fun clzy2 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 48) (clzy1 x)) (_ bv0 16)) (bvshl (clzy1 x) (_ bv16 64)) (clzy1 x)))
(define-fun clzy3 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 56) (clzy2 x)) (_ bv0 8)) (bvshl (clzy2 x) (_ bv8 64)) (clzy2 x)))
(define-fun clzy4 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 60) (clzy3 x)) (_ bv0 4)) (bvshl (clzy3 x) (_ bv4 64)) (clzy3 x)))
(define-fun clzy5 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 62) (clzy4 x)) (_ bv0 2)) (bvshl (clzy4 x) (_ bv2 64)) (clzy4 x)))
(define-fun clzy6 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 63) (clzy5 x)) (_ bv0 1)) (bvshl (clzy5 x) (_ bv1 64)) (clzy5 x)))
(define-fun clz64 ((x (_ BitVec 64))) (_ BitVec 64) (bvadd (bvadd (bvadd (bvadd (bvadd (ite (= ((_ extract 63 32) x) (_ bv0 32)) (_ bv32 64) (_ bv0 64)) (ite (= ((_ extract 63 48) (clzy1 x)) (_ bv0 16)) (_ bv16 64) (_ bv0 64))) (ite (= ((_ extract 63 56) (clzy2 x)) (_ bv0 8)) (_ bv8 64) (_ bv0 64))) (ite (= ((_ extract 63 60) (clzy3 x)) (_ bv0 4)) (_ bv4 64) (_ bv0 64))) (ite (= ((_ extract 63 62) (clzy4 x)) (_ bv0 2)) (_ bv2 64) (_ bv0 64))) (ite (= ((_ extract 63 63) (clzy5 x)) (_ bv0 1)) (_ bv1 64) (_ bv0 64))))
(define-fun prod ((x (_ BitVec 128)) (y (_ BitVec 64))) (_ BitVec 192)
  (bvmul ((_ zero_extend 64) x) ((_ zero_extend 128) y)))
; parts(x): the field, the significand and the exponent of its least bit
(define-fun fieldof ((x (_ BitVec 64))) (_ BitVec 64) (bvand (bvlshr x (_ bv52 64)) (_ bv2047 64)))
(define-fun mantissaof ((x (_ BitVec 64))) (_ BitVec 64) (bvand x #x000FFFFFFFFFFFFF))
(define-fun sigof ((x (_ BitVec 64))) (_ BitVec 64)
  (ite (= (fieldof x) (_ bv0 64)) (mantissaof x) (bvor (mantissaof x) #x0010000000000000)))
(define-fun expof ((x (_ BitVec 64))) (_ BitVec 64)
  (ite (= (fieldof x) (_ bv0 64)) (bvneg (_ bv1074 64)) (bvsub (fieldof x) (_ bv1075 64))))
(define-fun ma () (_ BitVec 64) (sigof ab))
(define-fun mb () (_ BitVec 64) (sigof bb))
(define-fun ashift () (_ BitVec 64) (clz64 ma))
(define-fun numerator () (_ BitVec 128) (bvshl ((_ zero_extend 64) (bvshl ma ashift)) (_ bv63 128)))
(define-fun sticky () (_ BitVec 128) (ite (= r (_ bv0 128)) (_ bv0 128) (_ bv1 128)))
(define-fun m () (_ BitVec 128) (bvor (bvshl q (_ bv1 128)) sticky))
(define-fun e () (_ BitVec 64) (bvsub (bvsub (bvsub (bvsub (expof ab) ashift) (_ bv63 64)) (_ bv1 64)) (expof bb)))
; the division's defining property: numerator = q mb + r with r < mb (the code's `/` and `%` on u128)
(define-fun divided () Bool
  (and (= ((_ zero_extend 64) numerator) (bvadd (prod q mb) ((_ zero_extend 64) r)))
       (bvult r ((_ zero_extend 64) mb))))
; claim (the definitions above are what the vectors check)
; finite nonzero operands
(assert (distinct (fieldof ab) (_ bv2047 64)))
(assert (distinct (sigof ab) (_ bv0 64)))
(assert (distinct (fieldof bb) (_ bv2047 64)))
(assert (distinct (sigof bb) (_ bv0 64)))
(assert divided)
(assert (not (and (bvuge q (bvshl (_ bv1 128) (_ bv73 128))) (bvult q (bvshl (_ bv1 128) (_ bv127 128)))
                  (bvsge e (bvneg (_ bv2300 64))) (bvsle e (_ bv2200 64)))))
(check-sat)
