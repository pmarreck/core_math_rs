# Recent (2023-2026) verification of floating-point math libraries and numeric code, with emphasis on Rust and correctly rounded functions

Research limits: about 15 search/fetch calls. Snippets were mostly from search summaries; full papers were rarely read. Items marked (unverified) were not confirmed in a primary source. "Not found" means my searches did not surface it, not that it does not exist.

## 1. Verified or proof-carrying libm efforts (RLIBM, CORE-MATH, CRlibm, LLVM libc, Coq/Isabelle/HOL Light, Arm/Intel/AMD)

### Takeaway
No machine-checked, end-to-end proof of a complete correctly rounded libm function in all four rounding modes was found. The correctly rounded libraries (CORE-MATH, RLIBM, LLVM libc) rest on analysis plus exhaustive or worst-case testing. Machine-checked proofs exist for single functions or error analyses (CRlibm log via Gappa, Harrison's exp, a 2024 Coq exp enclosure, Arm's division), usually on a hand-translated model.

### Cited Findings
- RLIBM project (Rutgers) publication list: PLDI 2021 RLIBM-32, POPL 2022 RLIBM-ALL (Distinguished Paper), PLDI 2022 RLIBM-PROG, CGO 2023 fast polynomial evaluation, PLDI 2024 "Maximum Consensus Floating Point Solutions for Infeasible Low-Dimensional LPs", PLDI 2025 RLIBM-MultiRound (correct results without regard to the application's rounding mode), VSS 2025 fast trig. — [RLIBM page](https://people.cs.rutgers.edu/~sn349/rlibm/)
- The RLIBM page describes no formal proofs of its implementations. It frames correctness "for all inputs" as an LP problem. It lists an NSF 2023 grant titled "Efficient, Deterministic and Formally Certified Methods" but shows no results from it. — [RLIBM page](https://people.cs.rutgers.edu/~sn349/rlibm/)
- RLIBM-ALL: one polynomial gives correct results for all five IEEE rounding modes using round-to-odd; tested on 161 representations, for 32-bit float; this is test-based validation, not a machine-checked proof. Scope is binary32 and smaller formats, not binary64. — [RLIBM-ALL arXiv 2108.06756](https://arxiv.org/pdf/2108.06756)
- CORE-MATH project paper: ARITH 2022, pp. 26-34 (Sibidanov, Zimmermann, Glondu), demonstrated on binary32 powf and binary64 cbrt. — [core.ac.uk record](https://core.ac.uk/works/138969954)
- CORE-MATH methodology: exact, midpoint and hard-to-round cases computed with the BaCSeL tool; exhaustive checks for binary32 univariate and bivariate functions and tests for binary64. These are testing/search methods, not proofs. — [LLVM libc math docs search result summary](https://libc.llvm.org/math); [CORE-MATH talk slides](https://members.loria.fr/PZimmermann/talks/core-math-fpbench2023.pdf)
- Hard-to-round (table maker's dilemma) for binary64 univariate functions is reported as now solved (Lefèvre, Zimmermann, Ly line of work, ARITH 33 era). This supplies the bounds, but the bounds come from a computer search, not a proof assistant. — [Lefèvre arith33](https://www.vinc17.net/research/papers/arith33.pdf)
- Accuracy comparison of libraries by Gladman, Innocente, Mather, Zimmermann (Aug 2025): correct rounding is now known for most binary64 functions at low cost; IEEE 754-2019 does not require it. (Only seen via search summary.) — [search result](https://www.vinc17.net/research/papers/arith33x.pdf) (unverified attribution to this URL)
- LLVM libc states the aim "correctly rounded for all rounding modes" by default, uses the current FP environment rounding mode, and validates against MPFR and CORE-MATH. No formal proofs mentioned. — [LLVM libc math](https://libc.llvm.org/math)
- Microsoft C++ blog (dated 2026-09-16 per the page): MSVC uses LLVM-libc for math; claims correct rounding in nearest, up, down, toward zero; worst-case bounds "proven" via exhaustive search (it points to an ARITH 2026 paper I could not locate); intermediate precision never above 128 bits; Ziv rounding test passes >99.99% of inputs; fast path double-double with FMA, fallback fixed 128/256-bit integer path. No proof assistant described. — [MS DevBlogs](https://devblogs.microsoft.com/cppblog/bringing-correctly-rounded-math-to-production-with-llvm-libc/)
- Foundational, reusable: Gappa certified CRlibm (correct rounding in the four IEEE modes) and the correctly rounded log case study (Daumas, Melquiond, 2008); Gappa emits Coq or HOL Light proofs. — [Gappa/CRlibm arXiv 0801.0523](https://arxiv.org/pdf/0801.0523)
- Foundational: Harrison's HOL Light proof of an IEEE exp (error under 0.54 ulp) and Intel Itanium division/sqrt/log/sin verifications, circa 2000-2010. — [Harrison exp](https://www.cl.cam.ac.uk/~jrh13/papers/tang.html). No 2023-2026 Harrison/Intel libm results found.
- ITP 2024: "End-To-End Formal Verification of a Fast and Accurate ..." (CoqInterval, a verified FP algorithm giving a pair of floats enclosing exp x, with an "exp" application; proof checks in under 8 s per search summary). I could not read the PDF body, so authors, rounding-mode coverage and trusted base are not confirmed. — [ITP 2024 PDF](https://drops.dagstuhl.de/storage/00lipics/lipics-vol309-itp2024/LIPIcs.ITP.2024.14/LIPIcs.ITP.2024.14.pdf)
- Arm, 2025-09-04: Gappa + Rocq verified the error bound of the `ddiv` assembly routine in Arm Optimized Routines (only the error analysis, not the whole function). The Gappa input was hand-translated; chain was machine code, Python, Gappa, with checks by bit-for-bit comparison on test inputs. Trusted base: Gappa/Rocq plus an unverified translation. The proof effort found a bug in a 2009 hand analysis (failing input 6498463766869566.0 / 8620720919674879.0, one ulp off) and led to a fix. — [Arm blog part 2](https://developer.arm.com/community/arm-community-blogs/b/embedded-and-microcontrollers-blog/posts/formally-verifying-a-floating-point-division-routine-with-gappa-p2)
- Arm blog series note: the author states there is a good chance the Gappa input does not match the machine code, because a translation mistake occurred. Same source as above.
- Related, not libm: Why3/C roundoff bounds for LogSumExp (2025-26, Springer FMSD) and an ITP 2025 talk using PVS, Frama-C and Gappa. — [LogSumExp](https://link.springer.com/article/10.1007/s10703-026-00497-6); [ITP 2025](https://drops.dagstuhl.de/storage/00lipics/lipics-vol352-itp2025/html/LIPIcs.ITP.2025.41/LIPIcs.ITP.2025.41.html)

### Inferences
- The state of the art for correctly rounded libm correctness, including CORE-MATH, is: algebraic error analysis in the paper, plus hard-case search, plus exhaustive (binary32) or sampled/hard-case (binary64) testing. The project's SMT lemmas on the rounding reasoning are at least as rigorous as what the upstream projects publish.
- Gappa + Rocq/Coq remains the standard for machine-checked error bounds, and typically on a model of the code.
- Arm's experience (a 16-year-old hand analysis was wrong) supports adding machine-checked error analysis even when tests pass.

### Gaps
- No Intel, AMD or Arm verified libm release notes for 2023-2026 found beyond the Arm division post.
- No Isabelle/HOL Light libm result for 2023-2026 found. The ITP 2024 paper details were unreadable.
- ARITH 2026 paper referenced by the Microsoft blog not located.
- No proof that CRlibm/metalibm output is still maintained with new proofs in 2023-2026 (not searched specifically).

## 2. Proofs about Rust numeric code (Kani, verify-rust-std, libm crate, compiler-builtins, rustc_apfloat)

### Takeaway
Rust verification work in 2023-2026 targets undefined behavior and memory safety, not IEEE correctness or rounding. I found no proof of any Rust float routine's rounding behavior with Kani, Creusot, Verus, Prusti or Aeneas.

### Cited Findings
- verify-rust-std (Kani-centered, community effort): 6 of 9 completed challenges use Kani; a "numeric primitives" challenge is complete. — [Lessons learned arXiv 2510.01072](https://arxiv.org/html/2510.01072v2)
- Kani blog Dec 2024: verifies absence of UB for numeric methods, including `to_int_unchecked` for f16/f32/f64/f128. This is safety, not accuracy. — [Kani blog](https://model-checking.github.io/kani-verifier-blog/2024/12/02/safety-of-methods-for-numeric-primitive-types.html)
- A 2025 arXiv application paper says Kani encodes float operations bit-precisely via CBMC, and long chains of float operations can make the solver query too hard. — [arXiv 2611.32894](https://arxiv.org/pdf/2611.32894) (arXiv id as returned by search; I did not open it)
- Kani issue #2669 concerns incorrect float results from `%`; suggested the root fix may need CBMC changes. This indicates float modeling gaps in the tool. — [Kani issue 2669](https://www.github.com/model-checking/kani/issues/2669)
- Kani is bounded by default and checks a subset of Rust UB. — [verify-rust-std lessons](https://arxiv.org/html/2510.01072v2)
- Challenge 15 (SIMD intrinsics) was done by randomized testing of executable models of 565 intrinsics, not proof. — [Verifying the Rust Standard Library arXiv 2606.17374](https://arxiv.org/pdf/2606.17374) (via search summary)
- Verus: `the-q` crate offers exact rational arithmetic with verified directed rounding, on rationals not f64. — [docs.rs the-q](https://docs.rs/crate/the-q/0.1.0)
- A Verus SDP paper axiomatizes floating point as exact reals, i.e. avoids rounding reasoning. — [arXiv 2611.25174](https://arxiv.org/pdf/2611.25174)
- Aeneas/Lean pipelines for Rust (an AI-prover experience report, arXiv 2605.30106) model numbers as integers/rationals; floats are listed as a limitation in a Lean-backed Rust verifier paper. — [arXiv 2605.30106](https://arxiv.org/html/2605.30106); [VeriContest arXiv 2610.03994](https://arxiv.org/pdf/2610.03994)
- Rust `libm` crate: changelog (0.2.12) says "Port the CORE-MATH version of `cbrt`", the only CORE-MATH port I found; its `env.rs` uses a rounding-mode enum whose integer values match CORE-MATH's indexing. Both from docs.rs source. — [libm changelog](https://docs.rs/crate/libm/0.2.16/source/CHANGELOG.md); [env.rs](https://docs.rs/crate/libm/0.2.16/source/src/math/support/env.rs)
- A `core-math` crate exists as a `-sys` wrapper of the C CORE-MATH, not a pure-Rust port. — [docs.rs core-math](https://docs.rs/core-math)
- Miri has float tests (casts, rounding, mul_add, libm) but these are tests. — [Miri float.rs](https://rust.googlesource.com/miri/+/HEAD/tests/pass/float.rs)
- Survey: "Surveying the Rust Verification Landscape" (2024). I did not read it for float content. — [arXiv 2410.01981](https://arxiv.org/pdf/2410.01981)

### Inferences
- The project's pure-Rust directed-rounding emulation is, to my findings, ahead of published Rust verification work in what it tries to prove. No ready-made Rust tool proves f64 rounding properties of arbitrary code.
- Kani is the only found tool with bit-precise f32/f64 semantics on real Rust (via CBMC). It could serve for bounded or small-domain checks (e.g. a kernel such as a two-sum or a rounding step over all of binary32 symbolic), where it is a real-code analog of the SMT lemmas. Whether it scales to a full function body is doubtful given the solver-hardness note.

### Gaps
- Not found: any verification of `rustc_apfloat`, compiler-builtins soft-float add/mul/fma/conversions, or the Rust `libm` crate (Kani/Creusot or otherwise). I did not specifically fetch rust-lang/compiler-builtins or libm issue trackers.
- Not found: verify-rust-std challenge targeting `f64::to_bits`/float methods beyond UB checks. Contents of the "numeric primitives" challenge for floats unconfirmed.
- Which libm crate functions beyond cbrt are CORE-MATH ports: not found.

## 3. Verifying soft-float implementations against IEEE (SymFPU, SoftFloat, bit-blasting, exhaustive binary32)

### Takeaway
SymFPU (used by cvc5 and Bitwuzla, the project's two solvers) is itself a validated executable-and-symbolic soft-float library, so the SMT FP theory semantics are the project's trusted base. Soft-float verification is mostly differential testing and SMT equivalence, not proof-assistant proofs.

### Cited Findings
- SymFPU: bit-vector encodings of IEEE 754 operations usable both as an arbitrary-precision SoftFloat library and symbolically for bit-blasting; TACAS 2019 (Brain, Schanda, Sun) includes a verification argument; adopted by CVC4/cvc5, Bitwuzla, STP. — [TACAS 2019](https://link.springer.com/chapter/10.1007/978-3-030-17462-0_5); [Bitwuzla SMT-COMP 2020](https://arxiv.org/pdf/2006.01621)
- No machine-checked (Coq/Isabelle) proof of SymFPU itself was found; its assurance is the paper argument plus testing. — search summary, not a primary statement
- Bit-blasted FP formulas can be very large. — [Building Better Bit-Blasting](https://research.manchester.ac.uk/en/publications/building-better-bit-blasting-for-floating-point-problems/)
- ARCH HDL paper (arXiv 2607.23715) checks FP32 add/sub exhaustively against the SMT-LIB FloatingPoint theory with a miter, noting datapath width, not input space, controls miter size. (Hardware, not software.) — [arXiv 2607.23715](https://arxiv.org/pdf/2607.23715)
- NeurIPS 2026 paper reports LLM agents building and proving FP32 multiply and FMA correctly rounded in Lean for synthesizable hardware, sorry-free. (Hardware arithmetic, not libm.) — [NeurIPS 2026](https://neurips.cc/virtual/2026/161628)

### Inferences
- An SMT-based equivalence of the Rust code (as an FP or bit-vector term) against the SMT-LIB `fp.*` operations with an explicit rounding-mode argument is the established style and shares the project's current method. The distinct gain from moving to extraction is removing the manual text anchors.
- Exhaustive binary32 testing is the standard assurance for soft-float and CORE-MATH binary32 functions, and is feasible (2^32 inputs).

### Gaps
- No "verified Berkeley SoftFloat" or "verified compiler-rt softfloat" paper for 2023-2026 found.
- No recent paper specifically checking Rust compiler-builtins against IEEE found.

## 4. Translation validation, extraction to SMT, and LLM-assisted proofs for numeric code

### Takeaway
No tool was found that extracts Rust or LLVM IR straight-line float code to SMT FP proofs as a packaged workflow for libm. Credible LLM-assisted numeric proof work exists for hardware FP in Lean; for software libm I found none.

### Cited Findings
- Kani (Rust MIR to CBMC goto-program, bit-precise floats) is the closest existing "Rust extraction to SMT/SAT with float semantics". — [Kani paper (Amazon Science)](https://cdn.amazon.science/05/be/d3a0c9c241e1b6ffbf5b2e6eddb4/scipub-approval152129-47347564-kani-a-model-checker-for-rust.pdf); [arXiv 2607.01504](https://arxiv.org/pdf/2607.01504)
- Kani goto-transcoder backend can target ESBMC (k-induction, SMT), not yet used by challenges. — [lessons learned](https://arxiv.org/html/2510.01072v2)
- ITP 2025 talk (PVS, Frama-C, Gappa) lists verifying LLM-generated code as future work. — [ITP 2025](https://drops.dagstuhl.de/storage/00lipics/lipics-vol352-itp2025/html/LIPIcs.ITP.2025.41/LIPIcs.ITP.2025.41.html)
- InterFLOPBench evaluates 17 LLMs on floating-point error classification (90 C kernels); no soundness guarantees. — [alphaxiv 2606.31308](https://www.alphaxiv.org/abs/2606.31308)
- Melquiond 2026 slides on Gappa (engine and examples). — [slides](https://www.ens-lyon.fr/LIP/Pascaline/slides/20260122-Melquiond.pdf) (not read)
- AutoNumerics-Zero (2023) automatically discovers math function approximations; discovery, not verification. — [arXiv 2312.08472](https://arxiv.org/pdf/2312.08472)
- Numerical Fuzz (2024) type system for rounding error analysis; static bounds on a language model, not Rust. — [arXiv 2405.04612](https://arxiv.org/pdf/2405.04612)
- Rust-to-Lean with AI provers: experience report (2026) on pipeline, not floats. — [arXiv 2605.30106](https://arxiv.org/html/2605.30106)

### Inferences
- A practical route for this project: keep SMT lemmas, but generate the SMT term mechanically from the Rust source (macro, or MIR/LLVM IR extraction), then compare against the existing hand model. Not demonstrated by any source; it is my suggestion.
- LLM-written proofs are acceptable only when a kernel or solver checks them (Lean, Rocq, SMT proof certificates); an LLM output has no weight on its own.

### Gaps
- Not found: a tool that lifts LLVM IR or Rust MIR to SMT-LIB FP for libm kernels and compares them to a spec.
- Not found: LLM-generated Gappa/Coq proofs for libm.
- Not found: translation validation papers specific to float code 2023-2026 (not searched beyond one query).

## 5. Direct answers to key questions

### Takeaway
Actual-code verification (source/IR/binary) with a stated trusted base exists for Kani (UB checks, bit-precise floats), and for Gappa-on-assembly with a hand-translated model (Arm). Largest verified correctly rounded efforts remain 2008-era CRlibm/Gappa and Harrison's HOL Light exp; no tool was found proving full exp/log in all modes on real code.

### Cited Findings
- Actual code: Kani on Rust MIR; trusted base is Kani/CBMC translation and solver (limits in section 2). — [Kani lessons](https://arxiv.org/html/2510.01072v2)
- Hand model: Arm ddiv (Gappa+Rocq, hand-translated, tested equal). — [Arm blog](https://developer.arm.com/community/arm-community-blogs/b/embedded-and-microcontrollers-blog/posts/formally-verifying-a-floating-point-division-routine-with-gappa-p2)
- Scale: CRlibm correct rounding in four modes certified with Gappa (2000s). — [Gappa paper](https://arxiv.org/pdf/0801.0523)
- Reusable directly: Gappa (Coq/Rocq proof output) for polynomial/rounding error bounds; Bitwuzla/cvc5 via SymFPU for bit-exact FP equivalence; BaCSeL worst-case data and CORE-MATH exhaustive binary32 checks; MPFR differential tests (as LLVM libc does).

### Inferences
- Highest-value additions, ordered by my judgment: (1) Gappa+Rocq certificates for the polynomial and error bounds of the approximations, which CORE-MATH only argues informally; (2) Kani harnesses over small kernels (error-free transformations, rounding adjustment) over all inputs, as a real-code check parallel to the SMT lemmas; (3) a mechanical, tested link between Rust source and SMT term replacing text anchors.
- Expect no off-the-shelf Rust tool; the project's approach is at the frontier.

### Gaps
- I did not verify claims in several search-summary-only sources; read the primary documents before citing (esp. arXiv ids 2606.17374, 2611.32894, 2607.01504, 2607.23715, 2605.30106, 2610.03994, 2611.25174, 2606.31308, and the ITP 2024 paper).
