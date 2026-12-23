; exp2_in::<TowardZero> (src/exp2/mod.rs): round_pair takes PAIR_EPS = 2^-62 (its
; least eps), the C's test EPS = 0x1.fdp-63, which is smaller. For every
; double-double fh + fl (their bits fhb and flb): where the C's test passes at
; PAIR_EPS, that is fh + (fl + PAIR_EPS) and fh + (fl - PAIR_EPS), each
; addition rounded toward zero, are equal, it passes at EPS too, with the same
; result. So a result of round_pair, which is the C's test's at PAIR_EPS
; (round_pair_towardzero.smt2), is the C's test's at EPS, exp2's (exp2_fast_towardzero.smt2
; joins the two). c_test is round_sum in each addition (round_sum_towardzero.smt2
; states it is the addition rounded toward zero). This file asserts the test at
; PAIR_EPS and the negation of the conclusion, in four pieces (the signs of fh
; and fl), each a query of its own (lemma.sh).
;
; fallback: the step for every pair of doubles, kept as an oracle and not in the default proof (the narrow
; form, exp2_fast_towardzero.smt2, does not use it); the flake builds it as proofsFallback, see README
;
; solvers: bitwuzla (cvc5 proves toward zero whole in 9186 s (2026-12-12), too long for the suite; Bitwuzla proves the whole lemma unsat in 2839 s (2026-12-11), and here each of the four pieces)
;
; anchor src/exp2/mod.rs: if let Some(r) = round_pair::<R>(fh, fl, PAIR_EPS) {
; anchor src/exp2/mod.rs: let Some(lb) = c_test::<R>(fh, fl, EPS) else {
; anchor src/exp2/mod.rs: const EPS: f64 = b(0x3c0fd00000000000);
; anchor src/exp2/mod.rs: /// 0x1.fdp-63.
; anchor src/exp2/mod.rs: `EPS` its line 372 (`eps`, 0x1.fdp-63)
; anchor src/exp2/mod.rs: const PAIR_EPS: f64 = b(0x3c10000000000000);
; anchor src/rounding/biased.rs: const MIN_EPS: f64 = f64::from_bits(0x3c10_0000_0000_0000);
; anchor src/rounding/biased.rs: pub(crate) fn c_test<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
; anchor src/rounding/biased.rs: let ub = round_sum::<R>(fh, round_sum::<R>(fl, eps));
; anchor src/rounding/biased.rs: let lb = round_sum::<R>(fh, round_sum::<R>(fl, -eps));
; anchor src/rounding/biased.rs: if ub == lb { Some(lb) } else { None }
(set-logic QF_BVFP)
(declare-const fhb (_ BitVec 64))
(declare-const flb (_ BitVec 64))
(define-fun fh () Float64 ((_ to_fp 11 53) fhb))
(define-fun fl () Float64 ((_ to_fp 11 53) flb))
; PAIR_EPS = 2^-62 and EPS = 0x1.fdp-63 (the swap control replaces this line)
(define-fun pair_eps () Float64 ((_ to_fp 11 53) #x3C10000000000000)) (define-fun eps () Float64 ((_ to_fp 11 53) #x3C0FD00000000000))
; c_test's two sums at an eps e
(define-fun ub ((e Float64)) Float64 (fp.add RTZ fh (fp.add RTZ fl e)))
(define-fun lb ((e Float64)) Float64 (fp.add RTZ fh (fp.add RTZ fl (fp.neg e))))
(define-fun passes ((e Float64)) Bool (fp.eq (ub e) (lb e)))
; what the vectors name: whether c_test gives Some at each eps, and its result
(define-fun passes_pair () Bool (passes pair_eps))
(define-fun result_pair () Float64 (lb pair_eps))
(define-fun passes_c () Bool (passes eps))
(define-fun result_c () Float64 (lb eps))
; claim (the definitions above are what the vectors check)
; piece hp-lp: (and (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b0))
; piece hp-ln: (and (= ((_ extract 63 63) fhb) #b0) (= ((_ extract 63 63) flb) #b1))
; piece hn-lp: (and (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b0))
; piece hn-ln: (and (= ((_ extract 63 63) fhb) #b1) (= ((_ extract 63 63) flb) #b1))
(assert (passes pair_eps))
(assert (not (and (passes eps) (= (lb eps) (lb pair_eps)))))
(check-sat)
