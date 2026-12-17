; round_scaled::<Upward> (src/rounding/scale.rs): for every nonzero m of at most
; 128 bits and every exponent e from -2300 to 2200 (the range of divide_exactly's
; call, which round_div_range.smt2 proves), the double it returns is the exact
; value (-1)^negative m 2^e rounded upward once, with the overflow and the
; subnormal range of IEEE 754. The exact value is stated in a binary format wide
; enough to hold it (15 exponent bits and 129 of precision: m converts exactly,
; and 2^e is a power of two in range), and rounded to binary64 in the mode by
; the SMT-LIB conversion. The flags the function also returns are not part of
; the claim. This file states the code and asserts the negation of the claim.
; Bitwuzla has no format of 129 bits of precision, so cvc5 (--fp-exp) is the
; one solver for this lemma.
;
; solvers: cvc5 (Bitwuzla has no floating-point format of 129 bits of precision)
; anchor src/rounding/scale.rs: RoundingMode::Upward => !negative && rem != 0,
; anchor src/rounding/scale.rs: pub(crate) fn round_scaled<R: Rounding>(negative: bool, m: u128, e: i64) -> (f64, Status) {
; anchor src/rounding/scale.rs: let top = 127 - i64::from(m.leading_zeros()) + e; // 2^top <= value < 2^(top+1)
; anchor src/rounding/scale.rs: let l = (top - 52).max(-1074);
; anchor src/rounding/scale.rs: let shift = l - e;
; anchor src/rounding/scale.rs: return ((m << (-shift)) as u64, false);
; anchor src/rounding/scale.rs: (0, m, u128::MAX)
; anchor src/rounding/scale.rs: (0, m, 1u128 << 127)
; anchor src/rounding/scale.rs: (m >> shift) as u64,
; anchor src/rounding/scale.rs: m & ((1u128 << shift) - 1),
; anchor src/rounding/scale.rs: 1u128 << (shift - 1),
; anchor src/rounding/scale.rs: q += u64::from(goes_up::<R>(negative, q & 1 == 1, rem, half));
; anchor src/rounding/scale.rs: if q == 1 << 53 {
; anchor src/rounding/scale.rs: q = 1 << 52;
; anchor src/rounding/scale.rs: let field = if q >= 1 << 52 { l + 52 + 1023 } else { 0 };
; anchor src/rounding/scale.rs: if field >= 2047 {
; anchor src/rounding/scale.rs: return (overflow::<R>(negative), Status::OVERFLOW | Status::INEXACT);
; anchor src/rounding/scale.rs: (field as u64) << 52 | (q - (1 << 52))
; anchor src/rounding/scale.rs: let sign = u64::from(negative) << 63;
; anchor src/rounding.rs: RoundingMode::Upward => !negative,
; anchor src/rounding.rs: let magnitude = if infinity { f64::INFINITY } else { f64::MAX };
(set-logic QF_BVFP)
; the sign: negative is the low bit (a hexadecimal digit, so that vectors can fix it)
(declare-const nb (_ BitVec 4))
(declare-const m (_ BitVec 128))
(declare-const e (_ BitVec 64))
(define-fun clzx1 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 64) x) (_ bv0 64)) (bvshl x (_ bv64 128)) x))
(define-fun clzx2 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 96) (clzx1 x)) (_ bv0 32)) (bvshl (clzx1 x) (_ bv32 128)) (clzx1 x)))
(define-fun clzx3 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 112) (clzx2 x)) (_ bv0 16)) (bvshl (clzx2 x) (_ bv16 128)) (clzx2 x)))
(define-fun clzx4 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 120) (clzx3 x)) (_ bv0 8)) (bvshl (clzx3 x) (_ bv8 128)) (clzx3 x)))
(define-fun clzx5 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 124) (clzx4 x)) (_ bv0 4)) (bvshl (clzx4 x) (_ bv4 128)) (clzx4 x)))
(define-fun clzx6 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 126) (clzx5 x)) (_ bv0 2)) (bvshl (clzx5 x) (_ bv2 128)) (clzx5 x)))
(define-fun clzx7 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 127) (clzx6 x)) (_ bv0 1)) (bvshl (clzx6 x) (_ bv1 128)) (clzx6 x)))
(define-fun clz128 ((x (_ BitVec 128))) (_ BitVec 64) (bvadd (bvadd (bvadd (bvadd (bvadd (bvadd (ite (= ((_ extract 127 64) x) (_ bv0 64)) (_ bv64 64) (_ bv0 64)) (ite (= ((_ extract 127 96) (clzx1 x)) (_ bv0 32)) (_ bv32 64) (_ bv0 64))) (ite (= ((_ extract 127 112) (clzx2 x)) (_ bv0 16)) (_ bv16 64) (_ bv0 64))) (ite (= ((_ extract 127 120) (clzx3 x)) (_ bv0 8)) (_ bv8 64) (_ bv0 64))) (ite (= ((_ extract 127 124) (clzx4 x)) (_ bv0 4)) (_ bv4 64) (_ bv0 64))) (ite (= ((_ extract 127 126) (clzx5 x)) (_ bv0 2)) (_ bv2 64) (_ bv0 64))) (ite (= ((_ extract 127 127) (clzx6 x)) (_ bv0 1)) (_ bv1 64) (_ bv0 64))))
(define-fun rscaled ((sn Bool) (sm (_ BitVec 128)) (se (_ BitVec 64))) Float64
  (let ((v (fp.mul RNE ((_ to_fp_unsigned 15 129) RNE sm) (fp #b0 ((_ extract 14 0) (bvadd se (_ bv16383 64))) (_ bv0 128)))))
    ((_ to_fp 11 53) RTP (ite sn (fp.neg v) v))))
(define-fun negative () Bool (= ((_ extract 0 0) nb) #b1))
; i64 arithmetic as bit-vector arithmetic of 64 bits
(define-fun top () (_ BitVec 64) (bvadd (bvsub (_ bv127 64) (clz128 m)) e))
(define-fun top52 () (_ BitVec 64) (bvsub top (_ bv52 64)))
(define-fun least () (_ BitVec 64) (bvneg (_ bv1074 64)))
; (top - 52).max(-1074)
(define-fun l () (_ BitVec 64) (ite (bvsgt top52 least) top52 least))
(define-fun shift () (_ BitVec 64) (bvsub l e))
(define-fun wide-shift () (_ BitVec 128) ((_ zero_extend 64) shift))
(define-fun wide-down () (_ BitVec 128) ((_ zero_extend 64) (bvneg shift)))
; to_unit: the quotient (before the carry of goes_up), the part below the unit and half of it
(define-fun q0 () (_ BitVec 64)
  (ite (bvsle shift (_ bv0 64))
       ((_ extract 63 0) (bvshl m wide-down))
       (ite (bvsge shift (_ bv128 64))
            (_ bv0 64)
            ((_ extract 63 0) (bvlshr m wide-shift)))))
(define-fun rem () (_ BitVec 128)
  (ite (bvsle shift (_ bv0 64))
       (_ bv0 128)
       (ite (bvsge shift (_ bv128 64))
            m
            (bvand m (bvsub (bvshl (_ bv1 128) wide-shift) (_ bv1 128))))))
(define-fun half () (_ BitVec 128)
  (ite (bvsge shift (_ bv129 64))
       (bvnot (_ bv0 128))
       (ite (= shift (_ bv128 64))
            (bvshl (_ bv1 128) (_ bv127 128))
            (bvshl (_ bv1 128) (bvsub wide-shift (_ bv1 128))))))
(define-fun odd () Bool (= ((_ extract 0 0) q0) #b1))
; goes_up::<R>(negative, odd, rem, half)
(define-fun goes-up () Bool (and (not negative) (distinct rem (_ bv0 128))))
(define-fun q1 () (_ BitVec 64) (bvadd q0 (ite goes-up (_ bv1 64) (_ bv0 64))))
(define-fun carry () Bool (= q1 (bvshl (_ bv1 64) (_ bv53 64))))
(define-fun q2 () (_ BitVec 64) (ite carry (bvshl (_ bv1 64) (_ bv52 64)) q1))
(define-fun l2 () (_ BitVec 64) (ite carry (bvadd l (_ bv1 64)) l))
(define-fun normal () Bool (bvuge q2 (bvshl (_ bv1 64) (_ bv52 64))))
(define-fun field () (_ BitVec 64) (ite normal (bvadd (bvadd l2 (_ bv52 64)) (_ bv1023 64)) (_ bv0 64)))
(define-fun magnitude () (_ BitVec 64)
  (ite (= field (_ bv0 64))
       q2
       (bvor (bvshl field (_ bv52 64)) (bvsub q2 (bvshl (_ bv1 64) (_ bv52 64))))))
(define-fun sign () (_ BitVec 64) (ite negative #x8000000000000000 #x0000000000000000))
(define-fun max () Float64 ((_ to_fp 11 53) #x7FEFFFFFFFFFFFFF))
(define-fun inf () Float64 (_ +oo 11 53))
; overflow::<R>(negative)
(define-fun overflowed () Float64 (ite negative (fp.neg max) inf))
(define-fun result () Float64
  (ite (bvsge field (_ bv2047 64))
       overflowed
       ((_ to_fp 11 53) (bvor sign magnitude))))
; claim (the definitions above are what the vectors check)
(assert (distinct m (_ bv0 128)))
(assert (bvsge e (bvneg (_ bv2300 64))))
(assert (bvsle e (_ bv2200 64)))
(assert (not (= result (rscaled negative m e))))
(check-sat)
