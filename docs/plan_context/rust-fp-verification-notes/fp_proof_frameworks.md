# Formal verification frameworks and FP SMT solvers for IEEE 754 helper code (state as of 2026-12-09)

Method note: about 22 tool calls (web search/fetch plus local `nix eval`). Several PDFs (Bitwuzla CAV23 paper, Graillat-Muller NM 2025, Melquiond Jan 2026 Gappa slides, Bitwuzla SMT-COMP 2025 paper) could not be text-extracted; claims about their contents are therefore NOT made unless a source snippet gave them. Items from general background knowledge are labeled "unsourced background" and sit in Inferences/Gaps only.

## Q1. SMT FP solvers: performance, SMT-COMP 2024-2026, techniques

### Takeaway
Bitwuzla is the performance leader on QF_BVFP in SMT-COMP 2024 and 2025 (cvc5 second, then COLIBRI, Z3-Owl). Bitwuzla and cvc5 both solve via bit-blasting of SymFPU encodings. No SMT-COMP 2026 results were found.

### Cited Findings
- SMT-COMP 2025 QF_BVFP single query (527 benchmarks, 1200 s limit, generated 2025-08-11): Bitwuzla 527 solved, 558 s CPU; cvc5 527 solved, 3214 s CPU; Z3-Owl 510 (10 timeouts, 5 memouts); COLIBRI 462 (21 timeouts); colibri2 382. Bitwuzla won all categories — [SMT-COMP 2025 QF_BVFP](https://smt-comp.github.io/2025/results/qf_bvfp-single-query)
- SMT-COMP 2024 QF_BVFP (526 benchmarks, generated 2024-07-08): Bitwuzla 526 solved, 787 s CPU; cvc5 490 solved (36 unsolved), 4696 s; COLIBRI 457 (19 timeouts). Bitwuzla won every category — [SMT-COMP 2024 QF_BVFP](https://smt-comp.github.io/2024/results/qf_bvfp-single-query)
- SMT-COMP 2025 QF_BVFP unsat core: Bitwuzla 1587 of 1587; cvc5 1585 (2 timeouts). Model validation: both solved all 7025 — [unsat core](https://smt-comp.github.io/2025/results/qf_bvfp-unsat-core), [model validation](https://smt-comp.github.io/2025/results/qf_bvfp-model-validation)
- Search for SMT-COMP 2026 QF_BVFP results returned only 2024/2025 pages (today 2026-12-09); not found — [search result list incl. smt-comp.github.io/2025/results](https://smt-comp.github.io/2025/results/qf_bvfp-single-query)
- Bitwuzla uses word-blasting with SymFPU (library of bit-vector encodings of FP ops) — summary in search result citing [Bitwuzla site](https://bitwuzla.github.io) and [CAV23 paper](https://bitwuzla.github.io/data/NiemetzP-CAV23.pdf) (paper text not extracted)
- Bitwuzla 0.7.0: experimental FP formats disabled by default due to known SymFPU issues; only Float16/32/64/128 are non-experimental. 0.9.0: updated SymFPU "addresses fp.div encoding issues" (#130, #164); MPFR >= 4.2.1 required; experimental FP interpolation. 0.9.1: SymFPU 1.2.0, fixed fp.min/fp.max +/-0 underspecified case (#207, #208). 0.8.0 fixed printing of fp.to_ubv/fp.to_sbv (#149) — [Bitwuzla NEWS.md](https://raw.githubusercontent.com/bitwuzla/bitwuzla/main/NEWS.md) (NEWS gives no dates and does not label any entry "soundness")
- 2026 metamorphic-testing study (arXiv 2609.19735, 2026-09-17, SEFM 2026 extended): semantics-preserving simplifications of real-world FP queries slowed solvers by up to 33.4x (Z3), 5.6x (MathSAT), 4.5x (cvc5), 1.8x (Bitwuzla). So solve time is highly formulation-sensitive — [arXiv 2609.19735](https://arxiv.org/abs/2609.19735)
- StageSAT (arXiv 2601.04492, 2026-01-08): optimization-based FP satisfiability (SAT-side only; a zero objective gives a valid model); claims 99.4% recall on SAT cases, 0% false SAT, often 5-10x faster than bit-precise solvers on SMT-COMP'25 suites. Finds models, cannot prove UNSAT, so useless for proving lemmas (it helps only to find counterexamples fast) — [arXiv 2601.04492](https://arxiv.org/abs/2601.04492)
- Local installable versions (nixpkgs, evaluated 2026-12-09 on this machine): bitwuzla 0.9.1, cvc5 1.4.2, z3 5.4.1, colibri2 0.6, yices 2.7.0, alt-ergo 2.6.5, mpfr 4.2.2. `mathsat` is not an attribute in nixpkgs — local `nix eval nixpkgs#<pkg>.version`
- Bitwuzla bindings: bitwuzla-cxx 0.8.2 dated 2025-08-12 and 0.9.0 dated 2026-03-23 in OCaml changelog (binding dates, not necessarily solver release dates) — [search result: ocaml.org bitwuzla-cxx CHANGES](https://ocaml.org/p/bitwuzla-cxx/0.9.0/doc/CHANGES.html)

### Inferences
- The project's two-solver choice (Bitwuzla + cvc5) matches the two top SMT-COMP 2024/2025 QF_BVFP finishers; they are also the only two with zero timeouts on the 2025 set.
- Because both consume SymFPU-style encodings (Bitwuzla via SymFPU directly; cvc5's FP is also SymFPU-based per unsourced background), they are not fully independent for FP semantics bugs. Independent third opinions would be Z3 (own FP bit-blaster, not SymFPU, unsourced background), MathSAT (proprietary, own encoding, unsourced), COLIBRI (own, interval/constraint-based).
- Unsourced background on tractability techniques (verify before relying): splitting the input domain by exponent/binade (separate queries per exponent difference, e.g. for TwoSum-like lemmas), fixing rounding mode/format to small ones to validate the formulation (e.g. Float(3,5)/Float(5,11) exhaustively cross-checked, then scaling), asserting the negation with `fp.isNormal`/ranges to cut special cases, avoiding fp.mul/fp.fma/fp.div on full 53-bit significands inside one query (multiplier circuits are the blow-up), and using bit-vector (`QF_BV`) integer reasoning on significands rather than FP ops when possible.

### Gaps
- Exact SMT-COMP 2026 results: not found (may not be published as of search).
- Bitwuzla SMT-COMP 2025 system description PDF unreadable via the fetch tool; whether it describes new FP techniques is unknown.
- No source found quantifying QF_BVFP scaling with exponent/significand width or multiplier/fma cost for double precision.
- COLIBRI's FP technique details not retrieved.

## Q2. FP SMT solver soundness bugs 2020-2026; do two solvers suffice?

### Takeaway
Fuzzing campaigns have found soundness/invalid-model bugs in Z3 and cvc5 across theories (some in FP); I found no paper documenting FP-specific soundness bugs in Bitwuzla and no FP soundness-bug survey. Two solvers reduce but do not eliminate risk, especially since they share SymFPU lineage. Proof certificates are the real mitigation, and none were found for FP.

### Cited Findings
- OpFuzz/type-aware operator mutation found 184 soundness bugs in Z3 and CVC4 (all theories incl. FP; 2020) — [arXiv 2004.08799](https://arxiv.org/pdf/2004.08799)
- Once4All (2025): 45 bugs in Z3 and cvc5, 4 soundness; not FP-specific — [arXiv 2508.20340](https://arxiv.org/pdf/2508.20340)
- Grammar-based enumeration (ET, ACM 2024 DOI 10.1145/3689795): Z3 had the most correctness bugs in FP (5); latest cvc5 (1.1.2) then showed only invalid-model bugs in Arrays and FP — [ACM](https://dl.acm.org/doi/10.1145/3689795) (per search summary; full text not read)
- Octopus (oracle-guided validation, ACM 10.1145/3788862): bugs in Z3, cvc5, Bitwuzla, mostly soundness; not FP-specific — [ACM](https://dl.acm.org/doi/10.1145/3788862)
- STORM used differential testing, including MathSAT5, on QF_FP/QF_BVFP seeds — [STORM](https://pure.mpg.de/rest/items/item_3317765/component/file_3349104/content)
- Bitwuzla itself disabled experimental FP formats in 0.7.0 because of known SymFPU problems and fixed fp.div encoding issues in SymFPU updates (0.9.0), shown above — [NEWS.md](https://raw.githubusercontent.com/bitwuzla/bitwuzla/main/NEWS.md). Whether the fp.div issues were wrong-answer (soundness) bugs or performance/crash was not determined.
- SymFPU's original paper claims a verification argument for its encodings (per search summary) — [Bitwuzla SMT-COMP papers / SymFPU refs](https://bitwuzla.github.io)

### Inferences
- Because project lemmas use fp.add/fp.mul/fp.fma/fp.sqrt, fp.div bugs are not directly implicated, but anyone pinned to Bitwuzla < 0.9.0 and using fp.div should recheck. The project's 0.9.1 is after that fix.
- Two solvers help against random bugs, not against a shared-encoding bug (SymFPU is shared by Bitwuzla and, per background, cvc5). Mitigations that are independent of the solver: (a) cross-check each lemma on reduced formats exhaustively with a plain executable model (Rust enumeration over a toy format such as 3-bit significand), (b) run the same lemma through Z3 or Gappa/Flocq for at least the smallest-core lemmas, (c) differential testing of the lemma's claimed property with random/hard-case inputs against MPFR, (d) check SAT-side controls: each lemma with a deliberately broken variant must return SAT with a counterexample (the project already has `tests/proofs/controls.sh` per git status).

### Gaps
- No FP-specific soundness-bug census for 2020-2026 found; no Bitwuzla/cvc5 FP soundness issue list retrieved (GitHub issue trackers not searched directly).
- Whether either solver emits checkable FP proofs: not found (unsourced background: cvc5 proof production for FP is not complete; Bitwuzla has none for FP).

## Q3. Interactive/library frameworks (Flocq, Gappa, Why3, Lean, HOL Light, Isabelle, PVS, roundoff tools)

### Takeaway
Flocq (Rocq) is the mature, widely used library with the relevant theorems; Gappa is the automatic prover for rounding-error bounds; Lean 4 now has several (mostly 2025-2026, partly LLM-assisted) formalizations that include TwoSum/Fast2Sum and all rounding modes, but their maturity is unproven.

### Cited Findings
- Flocq: Rocq library of about 66,000 lines and 2,200 theorems; applications Frama-C/Jessie and CompCert — [Boldo RAIM 2025 slides](https://raim2025.sciencesconf.org/data/program/slides_sylvie_boldo.pdf)
- nixpkgs (local `nix eval`, 2026-12-09): rocqPackages.flocq and coqPackages.flocq 4.2.2 (coq flocq license LGPL-3.0, flagged deprecated in meta); gappa 1.8.0 (CeCILL-2.1, plus a deprecated GPL entry); why3 1.8.2 (LGPL-2.1, meta flagged deprecated); frama-c 33.0; sollya 8.0; isabelle 2025-2. Solver licenses from nix meta: bitwuzla MIT, cvc5 GPL-3.0-only.
- Gappa: automatic prover of properties of FP/fixed-point code, straight-line; Frama-C support for round-off analysis via Gappa is limited to straight-line programs without conditionals — [search snippet citing Boldo/Marche et al. via core.ac.uk 132062245](https://core.ac.uk/download/132062245.pdf); also Gappa lacks native infinities/NaN support, making Why3 VCs hard to encode — [arXiv 2003.10623](https://arxiv.org/pdf/2003.10623)
- Melquiond gave a January 2026 talk "Gappa: Verifying Properties of Floating-Point Code" (slides unreadable by extractor) — [slides](https://www.ens-lyon.fr/LIP/Pascaline/slides/20260122-Melquiond.pdf)
- Why3 + SPARK: Fumex, Marche, Moy describe using SMT-LIB native FP (SMT solvers) alongside Alt-Ergo, Gappa and Coq — [arXiv 2001.02981 area / search result](https://arxiv.org/pdf/2001.02981) (snippet attribution only; ieee_float theory docs not fetched)
- Boldo-Filliatre-Melquiond, "Combining Coq and Gappa for certifying floating-point programs": Coq + Gappa for C programs via Why — [CNRS PDF](https://usr.lmf.cnrs.fr/~jcf/ftp/publis/calculemus09.pdf)
- ITP 2025 abstract: a double-precision FP implementation proven using Frama-C, PVS and Gappa (authors not confirmed) — [LIPIcs ITP 2025 #41](https://drops.dagstuhl.de/storage/00lipics/lipics-vol352-itp2025/html/LIPIcs.ITP.2025.41.html)
- Lean 4 / Flean (MinusGix/josephmckinsey): all five IEEE rounding modes with correctness, idempotence, monotonicity, negation symmetry; Fast2Sum exact for |a|>=|b| (`fast2Sum_pos_exact`), TwoSum exact (`twoSum_exact`), TwoProduct via FMA (`twoProduct_exact`), Veltkamp split, Sterbenz; about 47k lines, sorry-free per README; MIT/Apache-2.0; README states substantial parts were written with Claude Code and errors may remain — [GitHub Flean](https://github.com/minusgix/flean)
- FloatSpec (Beneficial AI Foundation): Lean 4 port of Flocq, Apache-2.0, v0.7.0, Mathlib v4.29.0, "no active sorry/admit/axioms" but roadmap lists Plus_error, Sterbenz, Round_odd as still in progress; project cautions to review translation fidelity — [Reservoir](https://reservoir.lean-lang.org/@Beneficial-AI-Foundation/FloatSpec)
- FloatLib (arXiv 2609.19352, v1 2026-09-16, v2 2026-12-04, George/Adkisson/Anandkumar): Lean 4 framework; IEEE binary/decimal, posits, P3109; rounding, exactness, error properties; tactics `float_decide`, `interval`, `roundoff`; reference arithmetic tested on >100M cases — [arXiv abs](https://arxiv.org/abs/2609.19352)
- FLoPS (arXiv 2602.15965): Lean formalization (~15,000 lines, on Mathlib) of P3109 formats including FastTwoSum results — [arXiv](https://arxiv.org/html/2602.15965v1)
- "When Double Rounding is Correct" (Saiki, Zorn, Richey, Tatlock; arXiv 2610.09005, Oct 2026): characterizes when double rounding is correct across formats/rounding modes; mechanized in Lean 4; used in MPFX — [arXiv](https://arxiv.org/abs/2610.09005)
- Lean's built-in `Float` is opaque to the logic, hence external formalizations — [Lean Zulip archive](https://leanprover-community.github.io/archive/stream/270676-lean4/topic/IEEE.20floats.html)

### Inferences
- For the project's needs the nearest-to-ready proof libraries are Flocq (mature) and Flean/FloatSpec (young, claimed sorry-free but AI-assisted or translated, requires fidelity review). A Lean proof is only as trustworthy as the match between the Lean spec and IEEE 754 semantics; mitigation is to state the theorem in terms of an independently validated model (e.g. executable `RoundingMode` model tested against hardware).
- None of the cited Lean libraries was shown to contain a theorem of the form "directed rounding emulated by RN arithmetic helper = IEEE RU/RD/RZ" for the project's specific helpers; that would be new work in any framework.
- Unsourced background (not verified here): Flocq contains `Fast2Sum`, `Plus_error`, `Mult_error`, `Round_odd` (round-to-odd) and `Boldo-Melquiond` FMA-emulation formalizations (Flocq ships `Pff/` legacy, `Prop/Div_sqrt_error`, `Prop/Round_odd`); HOL Light has Harrison's FP theory (used for Intel division/sqrt/exp verification); Isabelle/HOL has IEEE-754 formalizations in the AFP (Float, IEEE_Floating_Point by Yu/Brucker etc.); PVS has NASA's "ieee754" and "Interval" libs; Why3 has `ieee_float` (Float32/64 theories, Gappa/Alt-Ergo/SMT-FP drivers); FPTaylor/Daisy/Satire/Herbie bound or improve roundoff error of real expressions and do not prove bit-exact equalities like "helper == IEEE directed rounding."

### Gaps
- Direct fetch of Flocq theorem list, Why3 `ieee_float` docs, HOL Light, Isabelle AFP, PVS NASA libs, FPTaylor/Daisy/Satire/Herbie pages: not done (call budget). Their capabilities above are background, not sourced.
- No evidence about Flocq proofs for TwoSum under directed rounding "as emulated by RN".
- HAL page for the 2Sum paper was blocked (Anubis).

## Q4. Known formal results: 2Sum/Fast2Sum overflow, round-to-odd FMA emulation, RN-only emulation

### Takeaway
Boldo-Graillat-Muller (TOMS 2017) shows 2Sum/Fast2Sum are robust: results meaningful under non-RN rounding and nearly immune to overflow. A 2026 Lean paper pins down the exact overflow statement (Fast2Sum, binary formats with precision >= 3 in the original, all precisions in the new proof). Boldo-Melquiond round-to-odd FMA emulation is Coq-verified; Graillat-Muller (2025) do the same with RN only.

### Cited Findings
- Boldo, Graillat, Muller, "On the robustness of the 2Sum and Fast2Sum algorithms", ACM TOMS 44 (2017), DOI 10.1145/3054947: the algorithms stay meaningful under non-RN rounding and are nearly immune to overflow (search summary; paper body not read because HAL blocked) — [HAL](https://hal-ens-lyon.archives-ouvertes.fr/ensl-01310023)
- FLoPS paper reading of that work: Boldo et al. Theorem 5.1 shows the second operation of Fast2Sum cannot overflow once |s| <= Mhi; the proof requires target format precision >= 3 bits. FLoPS proves, in Lean: Lemma 8 (s - a exact if |a+b| <= Mhi and ea >= eb), Theorem 10 (t = a+b-s exactly under RNE), Theorem 11 (for any rounding mode used to compute s, t is a faithful rounding of the error), Theorem 12 (Fast2Sum immune to intermediate overflow for all Signed formats, all precisions), Theorem 13 (if |a+b| > Mhi and |s| = Mhi, t = a+b-s exactly regardless of rounding mode). TwoSum is not analyzed there — [arXiv 2602.15965](https://arxiv.org/html/2602.15965v1)
- Boldo & Melquiond, "Emulation of a FMA and correctly rounded sums: proved algorithms using rounding to odd", IEEE Trans. Computers 57(4):462-471 (2008); checked in Coq — [typeset.io preprint](https://typeset.io/pdf/emulation-of-a-fma-and-correctly-rounded-sums-proved-bpx0vq3olz.pdf), [IEEE record](https://manuscript.isc.ac/Inventory/49/941136.htm)
- Kornerup, Lefevre, Louvet, Muller (IEEE TC 2012): for even radix, round-to-odd can be emulated with RN additions and a multiplication by 0.5; correctly rounded sum of three numbers — [paper](https://www.vinc17.net/research/papers/ieeetc2011-crsums.pdf)
- Graillat & Muller, Numerische Mathematik 2025: emulate FMA and correctly rounded sum of three numbers using only RN operations; notes round-to-odd not available in hardware or IEEE 754 — [NM 2025](https://graillat.perso.lip6.fr/papers/NM-2025.pdf) (via search summary; text not extracted)
- Martin-Dorel, Melquiond, Muller, BIT Numerical Mathematics 2013: effect of double rounding on Fast2Sum/2Sum — per search summary in [HAL result list](https://hal-ens-lyon.archives-ouvertes.fr/ensl-01310023)
- Saiki et al. 2026 (Lean 4): efficiently checkable condition for when double rounding is correct — [arXiv 2610.09005](https://arxiv.org/abs/2610.09005)

### Inferences
- The exact overflow caveat to take from the literature: a Fast2Sum/2Sum-based "directed rounding" helper is only proven exact when |a+b| (in infinite precision) does not exceed max finite, or in the saturation case (Theorem 13 above, new 2026 result for P3109-style saturating formats, not necessarily IEEE overflow-to-infinity). IEEE binary64 overflows to infinity (producing Inf/NaN in t), so the project still needs its own overflow precondition or overflow case split. This is an inference; the original TOMS theorem statement was not read.
- "RN(a + b + bias)" style tricks: no dedicated formal result found; the nearest are double-rounding conditions (Martin-Dorel et al.; Saiki et al. 2026) and Graillat-Muller RN-only emulation. Treat each such trick as needing its own proof (the project's SMT lemmas are the right tool).

### Gaps
- Exact theorem statements/hypotheses of BGM2017 (HAL blocked, PDF not extracted).
- No source found for "RN(a+b+bias)" directed-rounding tricks specifically.
- Whether Flocq contains the BGM overflow theorems: not verified.

## Q5. How CORE-MATH establishes correctness

### Takeaway
CORE-MATH relies on worst-case (hard-to-round) search (Lefevre/Muller, BaCSeL), certified error bounds (Gappa, computer-algebra bounds, Sollya-style polynomial approximation), exhaustive testing for binary32, and MPFR comparison; its directed-rounding modes rely on hardware rounding mode. I found no published machine-checked proof of the C code itself.

### Cited Findings
- Mission and coverage: open-source correctly rounded functions for binary32/binary64 (all C23 functions) plus some in extended/quad precision; binary32 tanh in AMD library, 30 binary32 functions in glibc — [Zimmermann RAIM 2022 talk](https://members.loria.fr/PZimmermann/talks/core-math-raim2022.pdf) and [glibc 2.42 note](https://homepages.loria.fr/PZimmermann/papers/glibc242.pdf) (via search summary)
- Repo check script runs exhaustive checks of binary32 univariate functions (`./check.sh --exhaustive [rounding_modes] $FUN`); binary32 has 2^32 - 2^24 non-special values so exhaustive testing is feasible — [mockingbirdnest/core-math mirror](https://github.com/mockingbirdnest/core-math)
- Hard-to-round input tables generated with BaCSeL; TMD fully solved for univariate binary64 functions via exhaustive search for trigonometric worst cases (paper authors not confirmed) — [Zimmermann glibc papers and Lefevre-Muller](https://perso.ens-lyon.fr/jean-michel.muller/TMDworstcases.pdf), search summary
- Gappa used to compute certified error bounds and generate formal proofs of function-evaluation error in Muller/Zimmermann workflow — search summary pointing to Zimmermann training modules [module5](https://members.loria.fr/PZimmermann/talks/module5.pdf) (not opened)
- cbrt binary64 methodology: exact cases, hard cases, fast path, accurate path; for a few hard cases the accurate path does not return the correctly rounded value and results are hardcoded (9 values) — search summary on [Zimmermann material](https://members.loria.fr/PZimmermann/talks/module4.pdf) (not opened; treat as unverified)
- Gladman, Innocente, Mather, Zimmermann 2025 accuracy comparison of libm implementations — mentioned in same search summary; link not retrieved.
- FPBench 2023 and ARITH 33 talk/papers by the CORE-MATH team exist — [fpbench2023 talk](https://members.loria.fr/PZimmermann/talks/core-math-fpbench2023.pdf), [vinc17 arith33x](https://www.vinc17.net/research/papers/arith33x.pdf) (not opened)

### Inferences
- Directed rounding in CORE-MATH C code is obtained by setting the hardware FP rounding mode (fenv) and designing the fast path to be correct for any rounding, with rounding-test and fallback; it is not justified by an RN-emulation argument. That is why this port's emulation helpers have no upstream proof to inherit (consistent with the task statement; the task statement itself, not a source).
- Correctness evidence for CORE-MATH is empirical plus pencil-and-paper/Gappa-checked error analysis; no end-to-end formal proof was found.

### Gaps
- No 2022-2026 CORE-MATH team paper with formal proofs found. CORE-MATH project site (core-math.gitlabpages.inria.fr) was not fetched.
- Exact roles of Gappa vs Sollya per function: not established.

## Q6. Which tools consume code automatically vs hand models; best route for machine-checked proofs of helpers

### Takeaway
For Rust there is no automatic route: Frama-C/WP, Why3/Gappa and Flocq consume C or Why code, not Rust. The most reliable path today for small helpers is exhaustive-by-solver (SMT QF_BVFP) for the helper-equals-IEEE statements, backed by (a) reduced-format exhaustive enumeration and (b) an interactive proof (Flocq or Lean) only for the highest-value lemmas.

### Cited Findings
- Frama-C/Jessie/Why toolchain sends VCs to Alt-Ergo, Gappa, and Coq/PVS fallback; Gappa applicability limited to straight-line code — [Boldo slides via search, college-de-france/core.ac.uk results](https://core.ac.uk/download/132062245.pdf)
- Why3/SPARK uses SMT-LIB native FP theory for FP VCs — [Fumex/Marche/Moy, via search result](https://arxiv.org/pdf/2001.02981)
- Frama-C 33.0 and Why3 1.8.2 and Gappa 1.8.0 in nixpkgs — local `nix eval`.
- Lean-based Rust verification (Aeneas) is covered by the writing-lean skill list in the project instructions (project CLAUDE.md names Aeneas for Rust); no evidence found of Aeneas handling f64.

### Inferences
- Unsourced background: Rust verifiers (Kani/CBMC, Prusti, Creusot, Verus) have limited or no real IEEE-754 semantics; Kani/CBMC model floats with SMT FP/bit-blasting and can prove properties of small f32/f64 functions bounded, but timing for 64-bit mul/fma matches the same QF_BVFP blow-up. Creusot translates to Why3 and can use Why3 floats. Not verified in this session.
- Answers to the key questions:
  1. Most reliable today: layered. Primary: SMT QF_BVFP lemmas for each helper, run on two solvers, plus reduced-format exhaustive enumeration as an independent oracle, plus unsat-control (broken-variant) checks. Highest assurance: restate the key lemmas in Flocq (mature; Rocq) or Flean/FloatSpec (Lean), with the SMT lemmas as cross-check. Gappa is only for error bounds on straight-line real-analysis facts, not bit-exact equality with IEEE directed rounding (inference; Gappa's capabilities per cited snippets).
  2. Scaling: time is dominated by FP multiplication/FMA/sqrt circuits on 53-bit significands and by formulation (metamorphic study: up to 33x for Z3, 4.5x cvc5, 1.8x Bitwuzla from equivalent rewrites). Best mitigations: restrict domain by case-splits (exponent ranges, sign), strengthen preconditions, rewrite to cheaper equivalent formulas, test on small formats first (all background/inference).
  3. Soundness: yes, solver bugs exist (Z3/cvc5 fuzzing evidence; Bitwuzla SymFPU encoding fixes), two solvers mitigate random bugs but are not fully independent; add independent oracles.
  4. Licenses (from nix meta): bitwuzla MIT; cvc5 GPL-3.0-only; Why3 LGPL-2.1; Flocq LGPL-3.0; Gappa CeCILL-2.1; Flean MIT/Apache-2.0; FloatSpec Apache-2.0 (young). MathSAT is not in nixpkgs (proprietary per background, unverified).

### Gaps
- Licenses for MathSAT and COLIBRI not verified.
- Kani/Creusot/Verus/Aeneas f64 support: not researched.
- HOL Light, Isabelle, PVS, FPTaylor, Daisy, Satire, Herbie status 2024-2026: not researched.
