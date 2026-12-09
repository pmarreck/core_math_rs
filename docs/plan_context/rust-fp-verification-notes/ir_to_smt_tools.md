# Tools that verify compiled code (LLVM IR / MIR / machine code) by translation to SMT, with IEEE 754 binary64 support

Research date: 2026-12-09. About 16 tool calls; several tools in the assignment (SeaHorn, angr, Remill/McSema, JFS, CBMC-on-LLVM, rustc_public) were NOT researched to primary-source depth. Claims below come from fetched pages or search snippets; where a claim is only from a search-engine summary it is marked "(search summary)". Facts that need a re-check against primary sources are listed under Gaps.

## 1. Which tools model LLVM float ops bit-precisely with the SMT FP theory, and for which solvers?

### Takeaway
Alive2 is the closest existing fit: it takes LLVM IR, models fadd/fma/fabs/copysign/fneg/fcmp/bitcast and the constrained intrinsics with all five rounding modes, and checks refinement with Z3. Crucible/SAW/Crux (What4) is bit-precise for float via SMT FP but its LLVM front end hardcodes RNE and does not appear to special-case llvm.fma, so it fits less well. Kani/CBMC (Rust MIR to goto-programs) and SMACK/Boogie are other bit-precise routes but do not take compiled LLVM IR of a monomorphized helper directly.

### Cited Findings
- Alive2 (AliveToolkit/alive2) is MIT licensed, has about 2,700 commits on master, and its `alive-tv` accepts either two IR files or one file with functions named `src` and `tgt`, which checks refinement of tgt by src. It can also be used online at alive2.llvm.org/ce. The README says nothing on FP support or fast-math. — [Alive2 README](https://github.com/AliveToolkit/alive2)
- Alive2's `ir/instr.cpp` has: `FAbs` and `FNeg` (flagged bitwise, using `v.fabs()` / `v.fneg()`), `CopySign` (bitwise, `a.copysign(b)`), `FMA` (`expr::fma(a,b,c,rm)`), `MulAdd` (fmuladd, nondeterministic between fused and unfused), `Canonicalize`, `FPTrunc`, a full `FCmp` (OEQ through UNO, TRUE, FALSE), `BitCast` via `toInt`/`fromInt`, and an `FpRoundingMode` member whose values map to `expr::rne()/rna()/rtp()/rtn()/rtz()`, plus a dynamic mode read from `s.getFpRoundingMode()`. (Page was truncated at 100k of 156k characters.) — [alive2 ir/instr.cpp](https://raw.githubusercontent.com/AliveToolkit/alive2/master/ir/instr.cpp)
- Alive2's `llvm_util/llvm2alive.cpp` maps `experimental_constrained_fadd/fsub/fmul/fdiv`, `experimental_constrained_fma` and `experimental_constrained_fmuladd` to `FpBinOp`/`FpTernaryOp`, maps plain `llvm::Intrinsic::fma` in the same case group, reads the rounding mode via LLVM's `ConstrainedFPIntrinsic::getRoundingMode()` (TowardPositive to `FpRoundingMode::RTP`, etc.), and has `parse_exceptions()` for ebIgnore/ebMayTrap/ebStrict. It does not mention the `strictfp` attribute. Unlisted intrinsics fall to `visitCallInst`, unsupported instructions give "ERROR: Unsupported instruction". (Fetch summarized by a small model; verify the exact case list in the source.) — [alive2 llvm2alive.cpp](https://raw.githubusercontent.com/AliveToolkit/alive2/master/llvm_util/llvm2alive.cpp)
- Alive2's NaN model, per its author on Discourse: it "used to have a fully non-deterministic NaN"; later arithmetic respects input payloads, e.g. "fadd NaN1, x yields a non-deterministic choice between NaN1 and the canonical NaN". Sign handling not stated, signaling NaN semantics acknowledged as unsure. Thread date is 2022-2023, not late 2026. — [Discourse "Semantics of NaN"](https://discourse.llvm.org/t/semantics-of-nan/66729?page=2)
- A commenter on llvm-project issue 43070 says Alive2 accepts a transform because the SMT-LIB FP theory has a single NaN and does not distinguish NaN kinds (search summary). — [llvm-project #43070](https://github.com/llvm/llvm-project/issues/43070)
- Alive2 can be wrong or approximate: a KAIST write-up reports a mismatch between Alive2 and LLVM semantics for `frem` (search summary). — [Optimuzz](https://prosys.kaist.ac.kr/optimuzz/posts/wrong-approximation-of-alive2/)
- LLVM bug 50281 lists Alive2 findings on `nsz` (output may be +0 or -0 nondeterministically) and `nnan` select. — [llvm.org/bz50281](https://llvm.org/bz50281)
- Alive-FP (SAS 2016) and LifeJacket (SOAP 2016) are the predecessors: they encode LLVM FP peepholes in SMT-LIB FP, including nnan/nsz/ninf, and added bitcast with FP at developers' request. — [Alive-FP](https://people.cs.rutgers.edu/%7Esn349/papers/alive-fp-sas16.pdf), [LifeJacket](https://arxiv.org/pdf/1603.09290)
- What4 has a `RoundingMode` type and `SymFloat = SymExpr sym (BaseFloatType fpp)`, with `asFloat` returning a LibBF `BigFloat` for constants; What4 test code has Z3 and CVC5 adapters. Crux's description says it can reason about float with the real theory or the SMT floating-point theory. The constructor list (RNE, RNA, RTP, RTN, RTZ) is from a search summary of What4 1.2 docs. — [What4 Interface.hs](https://github.com/GaloisInc/what4/blob/master/what4/src/What4/Interface.hs), [Crux article](https://www.galois.com/articles/crux-introducing-our-new-open-source-tool-for-software-verification), [What4 FloatHelpers](https://hackage.haskell.org/package/what4-1.2/docs/What4-Utils-FloatHelpers.html)
- crucible-llvm `Translation/Instruction.hs`: fadd/fsub/fmul/fdiv translate to `FloatAdd/Sub/Mul/Div` with hardcoded RNE; `fneg` to `FloatNeg`; ordered fcmp map directly, unordered ones are ordered OR is-NaN; bitcast of float goes through `FloatToBinary`/`FloatFromBinary`; fast-math flags are not referenced; no configurable rounding mode (RTZ only inside fptoui/fptosi range checks). — [crucible-llvm Instruction.hs](https://raw.githubusercontent.com/GaloisInc/crucible/master/crucible-llvm/src/Lang/Crucible/LLVM/Translation/Instruction.hs)
- crucible-llvm `Intrinsics/LLVM.hs` declares `llvm.fma.f32/f64`, `llvm.fabs.*`, `llvm.copysign.*`, `llvm.sqrt.*`, `llvm.fmuladd.*`; no `llvm.experimental.constrained` found. (The previous file did not special-case fma, so the fma handler lives here; its rounding mode was not read.) — [crucible-llvm Intrinsics/LLVM.hs](https://raw.githubusercontent.com/GaloisInc/crucible/master/crucible-llvm/src/Lang/Crucible/LLVM/Intrinsics/LLVM.hs)
- Crux-MIR is the Rust front end of Crux on the same infrastructure as SAW; panics become failed assertions. Crux paper is on arXiv 2410.18280 (Oct 2024). — [Crux paper](https://arxiv.org/abs/2410.18280)
- KLEE-Float: two groups added FP to KLEE (ASE 2017, Liew et al.), using Z3; before that KLEE concretized FP. Talks report the FP theory is very slow and suggest approximations. KLEE internal expression language tries to match Z3 semantics (from a 2025-era arXiv paper whose ID looked unusual; unverified). — [KLEE-Float](https://srg.doc.ic.ac.uk/projects/klee-float/), [ASE 2017](https://www.doc.ic.ac.uk/~afd/papers/2017/ASE.pdf)
- SMACK: Boogie gained an SMT-LIB-based FP type (arbitrary exponent/significand) in 2016 (Geisler), and SMACK models math.h on it; SMACK placed 7th in the SV-COMP 2017 floating-point category. — [Utah thesis page](https://collections.lib.utah.edu/details?id=2649381)
- Kani (Rust MIR to CBMC): soundness docs say CBMC's float reasoning is bit-precise IEEE 754 on the SAT backend, with caveats such as x87 extended precision. Issue #2669 shows a float `%` mismatch; CBMC issue #8596 shows float behavior changing between versions. — [Kani soundness](https://model-checking.github.io/kani/soundness.html), [Kani #2669](https://www.github.com/model-checking/kani/issues/2669), [CBMC #8596](https://github.com/diffblue/cbmc/issues/8596)
- Bitwuzla supports the five SMT-LIB rounding modes (RNE, RNA, RTN, RTP, RTZ) and its CAV 2023 paper covers its FP solver. — [Bitwuzla RoundingMode](https://bitwuzla.github.io/docs/cpp/enums/roundingmode.html), [CAV23](https://bitwuzla.github.io/data/NiemetzP-CAV23.pdf)

### Inferences
- Alive2 already contains the "small LLVM-IR-subset to SMT FP" translator the project is considering building, covering every op the helpers use (fma, bitcast, select, fcmp, fabs, copysign, integer ops). It targets Z3 only, so the second-solver cross-check (Bitwuzla, cvc5) would be lost unless the project keeps its SMT-LIB path.
- A spec for directed rounding could be written in LLVM IR as a constrained intrinsic, e.g. `@llvm.experimental.constrained.fadd.f64(a, b, metadata !"round.upward", metadata !"fpexcept.ignore")`, as the `tgt`/`src` of an `alive-tv` run, since llvm2alive maps constrained fadd/fma with rounding. This is my inference from the source reading; not tested. Whether Alive2 then yields a decisive result or a timeout for 64-bit fma-based helpers is unknown.
- Because Alive2 treats NaN results as nondeterministic (canonical NaN or input payload), a refinement check against a spec cannot prove a bit-exact NaN payload and sign. The project would have to constrain the NaN cases separately (assume non-NaN inputs, or check NaN-ness only). A custom translator can choose a deterministic hardware-like NaN model instead, which is a real advantage when bit-exactness for NaN matters.
- The crucible-llvm route is weaker for this job: RNE-only arithmetic is fine for the helpers (they use RNE hardware ops) but the spec side (RTP etc.) would have to be built through What4's API in Haskell, not from LLVM IR.

### Gaps
- Alive2 FP coverage as of 2026 (any late-2026 changes, open FP issues, whether `alive-tv` copes with fma-heavy 64-bit functions in reasonable time): not found. Alive2 scalability on `fp.fma` queries with Z3 is a known-hard case in general, but I have no measurement.
- Whether Alive2's FMA/fadd results under `expr::fma(...)` use Z3's `fp.fma` directly (likely, not read) and which Z3 version nixpkgs pins: not checked.
- SeaHorn FP support: not found. angr/claripy FP: not researched. Remill/McSema lifting of SSE/AVX/FMA: not researched. JFS: not researched. CBMC directly on LLVM IR via goto-cc: not researched (Kani covers MIR instead). ESBMC (which has an LLVM/clang frontend) not researched.
- Papers 2022-2026 on translation validation for FP: only Alive-FP/LifeJacket (2016) found; nothing newer located.

## 2. Directed-rounding specification and solver builtins

### Takeaway
SMT-LIB FP is the natural spec language (`(fp.add RTP a b)`), and Bitwuzla, cvc5 and Z3 all expose the five modes. In LLVM IR, only constrained intrinsics carry a static rounding mode, and Alive2 parses them. Crucible's LLVM front end does not.

### Cited Findings
- See section 1 for Alive2's RTP/RTN/RTZ/RNA mapping and for Bitwuzla's five modes.
- The LLVM community is moving away from constrained intrinsics: RFCs propose operand bundles ("fp.control") on ordinary FP intrinsics, and a March 2026 PR (#188297) would allow non-constrained math intrinsics in strictfp functions. — [RFC: Yet another strict FP](https://discourse.llvm.org/t/rfc-yet-another-strict-fp/90798), [RFC: Change of strict FP operation representation](https://discourse.llvm.org/t/rfc-change-of-strict-fp-operation-representation-in-ir/85021), [PR #188297](https://lists.llvm.org/pipermail/cfe-commits/Week-of-Mon-20260323/825736.html)
- A 2024 LLVM Dev Meeting talk says constrained intrinsics duplicate every intrinsic and are intended to strongly disable optimizations. — [Cranmer 2024](https://llvm.org/devmtg/2024-10/slides/techtalk/Cranmer-FloatingPoint-in-LLVM.pdf)

### Inferences
- A spec written with constrained intrinsics is at risk of LLVM-version churn (the RFCs above), so the spec in any LLVM-IR-based flow should be pinned to the exact LLVM version used by `alive-tv`/nixpkgs.
- The existing hand-written SMT-LIB spec side (`fp.add RTP`) is the most stable part. A hybrid is plausible: translate only the compiled helper to SMT-LIB and keep the SMT-LIB spec, so both Bitwuzla and cvc5 still check.

### Gaps
- Whether `alive-tv` accepts a constrained-intrinsic function as `src` and a plain-IR function as `tgt` end to end: not tested here.
- Z3's and cvc5's rounding-mode names/support: assumed to follow SMT-LIB, not fetched.

## 3. What rustc emits for f64 ops

### Takeaway
rustc lowers `f64::mul_add` to the fused intrinsic (`llvm.fma.f64`), not `llvm.fmuladd`, and Rust float ops follow IEEE 754 per RFC 3514 with no global fast-math. Exact fast-math-flag absence and the no-FMA-hardware libcall fallback were not confirmed from primary sources.

### Cited Findings
- `rustc_codegen_llvm/src/intrinsic.rs` maps Rust intrinsics `fma` to `llvm.fma`, `fmuladd` to `llvm.fmuladd`, `sqrt` to `llvm.sqrt`, `fabs` to `llvm.fabs`, `copysign` to `llvm.copysign`, selecting the overload by float type. No `fadd_fast`/`set_fast_math` seen in the first 100k of 138k characters. — [rustc intrinsic.rs](https://raw.githubusercontent.com/rust-lang/rust/master/compiler/rustc_codegen_llvm/src/intrinsic.rs)
- RFC 3514 (float semantics) specifies +, -, *, /, %, abs, copysign, mul_add, sqrt, casts and comparisons as IEEE 754-2008, notes that signaling NaNs can come out only if an input is signaling, and says the implementation already matched. — [RFC 3514](https://rust-lang.github.io/rfcs/3514-float-semantics.html)
- Rust docs describe `fmuladd` as fused only if the target supports it; `fma` is the always-fused variant. Fast-math in Rust exists only as opt-in intrinsics. — [fmuladdf64 docs](https://doc.rust-lang.org/nightly/core/intrinsics/fn.fmuladdf64.html), [pre-RFC thread](https://internals.rust-lang.org/t/pre-pre-rfc-floating-point-math-assumptions-fast-math/7162)
- LLVM's NaN rules (LangRef, PR #66579, 2023, prompted by Rust's needs): the sign of a NaN result of FP math ops is nondeterministic; payload is the preferred quiet NaN, an input NaN's payload, or target-specific; constrained intrinsics always return a QNaN; `bitcast`, `fneg`, `llvm.fabs` and `llvm.copysign` act on the bits and are not "FP math operations". x86-32 without SSE2 is a known violation. — [LangRef NaN change](https://llvm.googlesource.com/llvm-project/llvm/+/4b2a3a739bfc3a024fab53a072ec2191895007a2%5E), [PR thread](https://lists.llvm.org/pipermail/llvm-commits/Week-of-Mon-20230911/1207615.html), [Semantics of NaN](https://discourse.llvm.org/t/semantics-of-nan/66729)
- Rust issue 107247 argues NaN nondeterminism is acceptable and not forbidden by the standard. — [rust#107247](https://www.github.com/rust-lang/rust/issues/107247)

### Inferences
- Because `fneg`, `fabs`, `copysign` and `bitcast` are bitwise in LangRef, a translator can model them exactly (sign-bit manipulation) with no NaN nondeterminism. Only fadd/fsub/fmul/fma and similar produce nondeterministic NaN results; a translator can therefore map those to `fp.*` and state "NaN result is any NaN" or check NaN-ness only.
- Optimized IR for the helpers will contain `llvm.fma.f64` calls (not constrained intrinsics, and no fast-math flags unless the source uses the fast intrinsics). Without `+fma`, the backend lowers it to a libcall or software sequence, but that is below IR, so a verification at IR level is unaffected. This lowering is not confirmed from a source; it matters for the question "does the shipped machine code match the IR", which IR-level proof does not answer.

### Gaps
- Authoritative statement of the llvm.fma lowering without hardware FMA (libcall to `fma`): not found in this pass. LangRef fetch returned only the first 100k of ~494k characters, so the llvm.fma section was not read.
- Confirmation that rustc sets no fast-math flags on ordinary float ops: only an absence in the visible portion of intrinsic.rs; also check `rustc_codegen_llvm/src/builder.rs` (`fadd`, etc.).
- `-C target-feature=+fma` effect: not researched.

## 4. Custom LLVM-IR-subset-to-SMT-LIB translator: precedent and pitfalls

### Takeaway
It is a well-trodden approach (Alive, Alive-FP, LifeJacket, Alive2, KLEE, SMACK/Boogie, Crucible all do it) and for small loop-free helpers it is reasonable, but the precedents suggest the real pitfalls are poison/undef, NaN nondeterminism, and trusting the translator.

### Cited Findings
- Alive-FP, LifeJacket and Alive2 all encode LLVM FP in SMT-LIB FP (see section 1); LLVM nsz/nnan/ninf fast-math can introduce poison or nondeterminism (LLVM bug 50281; llvm-dev "nnan, ninf, and poison"). — [llvm-dev thread](https://lists.llvm.org/pipermail/llvm-dev/2020-September/145331.html)
- Alive2 has had semantic mismatches with LLVM (frem; NaN kinds), so even the mature translator is not an oracle. — see section 1 sources.

### Inferences
- The helpers are loop-free with only fp ops, fma, bitcast, integer add/and/shift, select, fcmp. Poison would arise only from `nuw/nsw/exact` flags, `shl` overshift, or fast-math flags. A translator can reject any instruction with those flags (fail early) rather than model poison.
- The translator is a trusted component. Mitigation consistent with the project's MFIC discipline: run the compiled helper concretely on many inputs and compare with the translator's model evaluated by the solver (or a model evaluator), and cross-check with Alive2 on the same IR where it terminates.
- Rust MIR exporters (Charon LLBC, rustc_public) sit above LLVM and before optimization, so they would verify different code than the optimized LLVM IR the project wants; I would not choose them for this goal. This is a judgment, not sourced.

### Gaps
- Charon: Apache-2.0, beta, "poorly documented", output is `.llbc` JSON; the page said nothing on floats. Aeneas dependence not confirmed from the page. — [Charon](https://github.com/AeneasVerif/charon). rustc_public/stable MIR and `-Zunpretty=mir`: not researched.
- Published precedent for a standalone "LLVM IR to SMT-LIB" library/exporter: none found beyond the tools above.

## 5. Maturity, maintenance, license, nixpkgs

### Takeaway
Alive2 (MIT) is packaged in nixpkgs; Crux/SAW, Kani, KLEE, SMACK status in nixpkgs was not verified.

### Cited Findings
- nixpkgs has `pkgs/by-name/al/alive2/package.nix`, first added as "alive2: init at 0-unstable-2024-09-23" (PR #341643), built with clang and LLVM 18 at the time; license MIT. — [nixpkgs commit](https://code.ornl.gov/nix/nixpkgs/-/commit/71b0f868709fff30ec6c37bdb7d3b3a3bded0a0d), [NGI Nix page](https://ngi.nixos.org/project/Alive2)
- Charon: Apache-2.0, 5,755 commits, beta. Alive2: MIT, 2,697 commits, last activity date not shown on the page. KLEE-Float: academic fork (COMSYS/klee-float) based on older KLEE; the newer KLEE poster (2024) mentions fixed-point approximation work. — sources above, [klee-float](https://github.com/COMSYS/klee-float)

### Inferences
- The nixpkgs alive2 package was pinned to LLVM 18 in 2024; late-2026 LLVM IR emitted by rustc's LLVM (likely 21 or 22) may contain newer intrinsics or attributes that an LLVM-18-based `alive-tv` cannot parse. That is a likely friction point, though I did not check the current nixpkgs version.

### Gaps
- Current (late 2026) nixpkgs versions for alive2, saw/crux, kani, klee, smack, bitwuzla, cvc5: not checked (search.nixos.org not fetched).
- Maintenance activity for Alive2, SAW, Crucible, Kani in 2025-2026: only indirect signals (Crux paper Oct 2024; a 2026 paper uses Kani; Alive2 mentioned in 2026-era discussions). Last-commit dates not found.
