; round_div::<Downward> (src/rounding/divide.rs): the result for every pair of
; doubles a and b (their bits ab and bb), with q and r the quotient and
; remainder of divide_exactly's division (their defining property is a
; hypothesis for operands that are finite and nonzero). It is a chain lemma:
; a NaN, an infinity or a zero operand gives the division to nearest, which is
; the division downward (round_div_special_downward.smt2); otherwise the call of
; round_scaled with m = 2 q + sticky and e = E - 1 (the range of
; round_div_range.smt2) gives the rounding of its exact value
; (round_scaled_downward.smt2), which is the rounding of the cell of the
; quotient (round_div_cell_downward.smt2). The claim is: result = the division
; downward for a special operand, and rcell otherwise (the rounding downward of the
; end of the cell [q, q + 1) 2^E that the mode takes). What it does not say is
; that rcell is IEEE's quotient for finite nonzero operands: the quotient lies
; in the cell by the division's defining property, but its link to the
; solvers' own division is out of reach (docs/plan_context/proofs.md), so the
; lemma does not cover it. `ieee` is that division, defined only for the
; vectors, which check it against the code. The nearest branch
; (`R::MODE == RoundingMode::Nearest`) is the division to nearest and is dead
; for a directed mode.
;
; by round_div_special_downward ((ab ab) (bb bb))
; by round_div_range ((ab ab) (bb bb) (q q) (r r))
; by round_scaled_downward ((nb nb) (m m) (e e))
; by round_div_cell_downward ((nb nb) (q q) (r r) (E ecell))
; opaque prod divrne divrm rscaled rcell
; solvers: cvc5 (the lemmas it follows from name a binary format of 129 bits, which Bitwuzla lacks)
;
; anchor src/rounding/divide.rs: let q = a / b;
; anchor src/rounding/divide.rs: if R::MODE == RoundingMode::Nearest || !a.is_finite() || !b.is_finite() || a == 0.0 || b == 0.0
; anchor src/rounding/divide.rs: divide_exactly::<R>(a, b)
; anchor src/rounding/divide.rs: let negative = a.is_sign_negative() != b.is_sign_negative();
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
; anchor src/rounding/scale.rs: RoundingMode::Downward => negative && rem != 0,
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
; anchor src/rounding.rs: RoundingMode::Downward => negative,
; anchor src/rounding.rs: let magnitude = if infinity { f64::INFINITY } else { f64::MAX };
(set-logic QF_BVFP)
(declare-const ab (_ BitVec 64))
(declare-const bb (_ BitVec 64))
(declare-const q (_ BitVec 128))
(declare-const r (_ BitVec 128))
(define-fun a () Float64 ((_ to_fp 11 53) ab))
(define-fun b () Float64 ((_ to_fp 11 53) bb))
(define-fun clzx1 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 64) x) (_ bv0 64)) (bvshl x (_ bv64 128)) x))
(define-fun clzx2 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 96) (clzx1 x)) (_ bv0 32)) (bvshl (clzx1 x) (_ bv32 128)) (clzx1 x)))
(define-fun clzx3 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 112) (clzx2 x)) (_ bv0 16)) (bvshl (clzx2 x) (_ bv16 128)) (clzx2 x)))
(define-fun clzx4 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 120) (clzx3 x)) (_ bv0 8)) (bvshl (clzx3 x) (_ bv8 128)) (clzx3 x)))
(define-fun clzx5 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 124) (clzx4 x)) (_ bv0 4)) (bvshl (clzx4 x) (_ bv4 128)) (clzx4 x)))
(define-fun clzx6 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 126) (clzx5 x)) (_ bv0 2)) (bvshl (clzx5 x) (_ bv2 128)) (clzx5 x)))
(define-fun clzx7 ((x (_ BitVec 128))) (_ BitVec 128) (ite (= ((_ extract 127 127) (clzx6 x)) (_ bv0 1)) (bvshl (clzx6 x) (_ bv1 128)) (clzx6 x)))
(define-fun clz128 ((x (_ BitVec 128))) (_ BitVec 64) (bvadd (bvadd (bvadd (bvadd (bvadd (bvadd (ite (= ((_ extract 127 64) x) (_ bv0 64)) (_ bv64 64) (_ bv0 64)) (ite (= ((_ extract 127 96) (clzx1 x)) (_ bv0 32)) (_ bv32 64) (_ bv0 64))) (ite (= ((_ extract 127 112) (clzx2 x)) (_ bv0 16)) (_ bv16 64) (_ bv0 64))) (ite (= ((_ extract 127 120) (clzx3 x)) (_ bv0 8)) (_ bv8 64) (_ bv0 64))) (ite (= ((_ extract 127 124) (clzx4 x)) (_ bv0 4)) (_ bv4 64) (_ bv0 64))) (ite (= ((_ extract 127 126) (clzx5 x)) (_ bv0 2)) (_ bv2 64) (_ bv0 64))) (ite (= ((_ extract 127 127) (clzx6 x)) (_ bv0 1)) (_ bv1 64) (_ bv0 64))))
(define-fun clzy1 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 32) x) (_ bv0 32)) (bvshl x (_ bv32 64)) x))
(define-fun clzy2 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 48) (clzy1 x)) (_ bv0 16)) (bvshl (clzy1 x) (_ bv16 64)) (clzy1 x)))
(define-fun clzy3 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 56) (clzy2 x)) (_ bv0 8)) (bvshl (clzy2 x) (_ bv8 64)) (clzy2 x)))
(define-fun clzy4 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 60) (clzy3 x)) (_ bv0 4)) (bvshl (clzy3 x) (_ bv4 64)) (clzy3 x)))
(define-fun clzy5 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 62) (clzy4 x)) (_ bv0 2)) (bvshl (clzy4 x) (_ bv2 64)) (clzy4 x)))
(define-fun clzy6 ((x (_ BitVec 64))) (_ BitVec 64) (ite (= ((_ extract 63 63) (clzy5 x)) (_ bv0 1)) (bvshl (clzy5 x) (_ bv1 64)) (clzy5 x)))
(define-fun clz64 ((x (_ BitVec 64))) (_ BitVec 64) (bvadd (bvadd (bvadd (bvadd (bvadd (ite (= ((_ extract 63 32) x) (_ bv0 32)) (_ bv32 64) (_ bv0 64)) (ite (= ((_ extract 63 48) (clzy1 x)) (_ bv0 16)) (_ bv16 64) (_ bv0 64))) (ite (= ((_ extract 63 56) (clzy2 x)) (_ bv0 8)) (_ bv8 64) (_ bv0 64))) (ite (= ((_ extract 63 60) (clzy3 x)) (_ bv0 4)) (_ bv4 64) (_ bv0 64))) (ite (= ((_ extract 63 62) (clzy4 x)) (_ bv0 2)) (_ bv2 64) (_ bv0 64))) (ite (= ((_ extract 63 63) (clzy5 x)) (_ bv0 1)) (_ bv1 64) (_ bv0 64))))
(define-fun prod ((x (_ BitVec 128)) (y (_ BitVec 64))) (_ BitVec 192)
  (bvmul ((_ zero_extend 64) x) ((_ zero_extend 128) y)))
(define-fun divrne ((x Float64) (y Float64)) Float64 (fp.div RNE x y))
(define-fun divrm ((x Float64) (y Float64)) Float64 (fp.div RTN x y))
(define-fun rscaled ((sn Bool) (sm (_ BitVec 128)) (se (_ BitVec 64))) Float64
  (let ((v (fp.mul RNE ((_ to_fp_unsigned 15 129) RNE sm) (fp #b0 ((_ extract 14 0) (bvadd se (_ bv16383 64))) (_ bv0 128)))))
    ((_ to_fp 11 53) RTN (ite sn (fp.neg v) v))))
(define-fun rcell ((cn Bool) (cq (_ BitVec 128)) (cr (_ BitVec 128)) (cE (_ BitVec 64))) Float64
  (let ((units (ite (and cn (distinct cr (_ bv0 128))) (bvadd cq (_ bv1 128)) cq)))
    (let ((v (fp.mul RNE ((_ to_fp_unsigned 15 129) RNE units) (fp #b0 ((_ extract 14 0) (bvadd cE (_ bv16383 64))) (_ bv0 128)))))
      ((_ to_fp 11 53) RTN (ite cn (fp.neg v) v)))))
(define-fun fieldof ((x (_ BitVec 64))) (_ BitVec 64) (bvand (bvlshr x (_ bv52 64)) (_ bv2047 64)))
(define-fun mantissaof ((x (_ BitVec 64))) (_ BitVec 64) (bvand x #x000FFFFFFFFFFFFF))
(define-fun sigof ((x (_ BitVec 64))) (_ BitVec 64)
  (ite (= (fieldof x) (_ bv0 64)) (mantissaof x) (bvor (mantissaof x) #x0010000000000000)))
(define-fun expof ((x (_ BitVec 64))) (_ BitVec 64)
  (ite (= (fieldof x) (_ bv0 64)) (bvneg (_ bv1074 64)) (bvsub (fieldof x) (_ bv1075 64))))
(define-fun special () Bool
  (or (fp.isNaN a) (fp.isInfinite a) (fp.isNaN b) (fp.isInfinite b) (fp.isZero a) (fp.isZero b)))
(define-fun signsdiffer () Bool (distinct ((_ extract 63 63) ab) ((_ extract 63 63) bb)))
; round_scaled's sign argument: the low bit of nb
(define-fun nb () (_ BitVec 4) (ite signsdiffer #x1 #x0))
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
(define-fun goes-up () Bool (and negative (distinct rem (_ bv0 128))))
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
(define-fun overflowed () Float64 (ite negative (fp.neg inf) max))
(define-fun scaled () Float64
  (ite (bvsge field (_ bv2047 64))
       overflowed
       ((_ to_fp 11 53) (bvor sign magnitude))))
; the code's result, and the specification
(define-fun result () Float64 (ite special (divrne a b) scaled))
(define-fun ecell () (_ BitVec 64) (bvadd e (_ bv1 64)))
(define-fun spec () Float64 (ite special (divrm a b) (rcell negative q r ecell)))
; the division in the mode, for the vectors
(define-fun ieee () Float64 (fp.div RTN a b))
; claim (the definitions above are what the vectors check)
(assert (=> (not special) divided))
(assert (not (= result spec)))
(check-sat)
