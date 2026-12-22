# Generating proofs from compiled code beats every Rust verifier

Research report, 2026-12-09, written from the four notes in [rust-fp-verification-notes](rust-fp-verification-notes/) (web research; claims the notes mark unverified stay marked).

No Rust verifier available in late 2026 can prove what core_math_rs needs, and none will replace the current SMT-LIB method. The best-suited path is to keep SMT-LIB QF_BVFP with `fp.add RTP`-style specifications and two solvers, and to remove the hand-copied model by generating the implementation side from the optimized LLVM IR of each monomorphized helper. The research found no Rust-native tool that combines bit-exact binary64, `fma`, `to_bits`/`from_bits` and a directed-rounding specification written in the proof language. Kani reaches real Rust but carries open float soundness bugs in its CBMC layer, Verus gained IEEE SMT support only in March 2026 and fixed a NaN-equality soundness bug in October 2026, and Creusot, Flux, Aeneas and KMIR are RNE-only, unrefined or unsupported for floats. No published proof of f32/f64 rounding for any Rust routine was found, so the project is already ahead of the published Rust record. A translator does not "prove" the shipped code. It shifts the trusted base from "a human copied the code correctly" to "a small, mechanically cross-checked translator plus rustc/LLVM faithfulness plus the solvers' shared FP semantics". That shift is worth making only if it is paired with independent controls, and the claims must say exactly that.

## No Rust verifier proves bit-exact directed rounding today

The Rust tools split into three groups. Kani compiles Rust MIR to CBMC and encodes floats bit-precisely, but its own documentation marks `fmaf64` and `sqrtf64` as "Partial" (results over-approximated) ([Kani intrinsics](https://model-checking.github.io/kani/rust-feature-support/intrinsics.html)). Seven float bugs filed in 2026 remain open as of 2026-12-09: NaN results modeled as signaling NaN `0x7ff0000000000001` so `to_bits()` properties about NaN are false ([kani#5080](https://github.com/model-checking/kani/issues/5080)); wrong float `%` ([kani#5013](https://github.com/model-checking/kani/issues/5013)); constant-folded division misrounding false ties ([kani#5078](https://github.com/model-checking/kani/issues/5078)); wrong rounding of `1.0 - 2^-54` under the Z3 backend, fixed in CBMC only after the pinned 6.11.0 ([kani#5168](https://github.com/model-checking/kani/issues/5168)); `f64::sqrt` off by up to 0.75 ulp on about 17% of random inputs ([kani#5247](https://github.com/model-checking/kani/issues/5247)); and a spurious failure in `mul_add` with an infinite addend or `0*inf` ([kani#5028](https://github.com/model-checking/kani/issues/5028)). The notes record that these issues were filed by AI-assisted auditing, and the researcher did not run the reproducers, so treat them as credible but unreproduced. More important than the bugs is a structural gap. CBMC has a rounding-mode variable, but no mechanism was found by which a Kani harness can set it, and a spec stub must itself be written in Rust ([CBMC manual](https://diffblue.github.io/cbmc/cprover-manual/md_modeling-floating-point.html)). A Kani proof would therefore need an exact-integer reference implementation as the oracle, which is a second hand-written model, weaker than `fp.add RTP`.

Verus has the opposite profile: IEEE floating-point SMT support merged 2026-03-06 ([PR 2229](https://github.com/verus-lang/verus/pull/2229)), but its `IeeeFloat` spec trait is RNE-only, lists no `fma`, and the float-equality encoding that confused bit equality with IEEE equality was a soundness bug fixed only on 2026-10-16 ([verus#3180](https://github.com/verus-lang/verus/issues/3180)). Verus's own vstd deliberately ships no float axioms ([examples/float.rs](https://github.com/verus-lang/verus/blob/main/examples/float.rs)). Creusot maps `f64` to Why3's `Float64` with RNE hard-coded and aborts on NaN literals ([creusot float.coma](https://github.com/creusot-rs/creusot/blob/master/prelude-generator/float.coma)). Aeneas reports "unsupported floats" ([aeneas#828](https://github.com/AeneasVerif/aeneas/issues/828)), KMIR lists floats as not supported ([feature checklist](https://github.com/runtimeverification/mir-semantics/blob/master/docs/feature-checklist.md)), and Flux leaves floats unrefined ([flux#1667](https://github.com/flux-rs/flux/issues/1667)). Crux-MIR is still adding float casts and intrinsic overrides ([crucible#1874](https://github.com/GaloisInc/crucible/issues/1874)). The std-library effort, verify-rust-std, covers float safety (absence of UB) and not arithmetic correctness ([challenge 11](https://github.com/model-checking/verify-rust-std/blob/main/doc/src/challenges/0011-floats-ints.md)). On packaging, the research found `cbmc`, `why3`, `bitwuzla` and `cvc5` in nixpkgs but no attribute for Kani, Verus, Creusot, ESBMC, Aeneas, Charon or SAW/Crux; this is by attribute name only, because the full search did not complete, so treat it as unconfirmed.

The wider verified-numerics record points the same way. Machine-checked libm work is old and model-based: Gappa certified CRlibm's correct rounding in the four modes ([Gappa/CRlibm](https://arxiv.org/pdf/0801.0523)), and Arm's September 2025 Gappa and Rocq proof of its `ddiv` error bound used a hand-translated model, with the author stating the translation could mismatch the machine code ([Arm blog](https://developer.arm.com/community/arm-community-blogs/b/embedded-and-microcontrollers-blog/posts/formally-verifying-a-floating-point-division-routine-with-gappa-p2)). That proof still found a one-ulp bug in a 2009 hand analysis, which is a good argument for the project's own effort. CORE-MATH itself rests on hard-case search, exhaustive binary32 checks and testing ([CORE-MATH talk](https://members.loria.fr/PZimmermann/talks/core-math-fpbench2023.pdf)), with directed modes obtained from the hardware rounding mode, so there is no upstream proof for the emulation helpers to inherit.

## Interactive provers settle the mathematics but never touch the code

Flocq (about 66,000 lines, 2,200 theorems) is the mature library ([Boldo RAIM 2025](https://raim2025.sciencesconf.org/data/program/slides_sylvie_boldo.pdf)), and the Lean 4 ecosystem now has several formalizations: Flean (about 47k lines, Fast2Sum, TwoSum, TwoProduct-by-FMA and all five rounding modes, but its README says substantial parts were written with Claude Code and errors may remain ([Flean](https://github.com/minusgix/flean))), FloatSpec (a Flocq port that lists Plus_error and Sterbenz as still in progress ([Reservoir](https://reservoir.lean-lang.org/@Beneficial-AI-Foundation/FloatSpec))) and FloatLib ([arXiv 2609.19352](https://arxiv.org/abs/2609.19352)). The FLoPS paper proves Fast2Sum's overflow immunity and faithful-error results in Lean, but for the P3109 saturating formats and not for IEEE overflow-to-infinity, and it does not analyze TwoSum ([FLoPS](https://arxiv.org/html/2602.15965v1)). The earlier Boldo, Graillat and Muller result on 2Sum/Fast2Sum robustness under non-RN rounding was not read in full by the researchers (the HAL page was blocked), so its exact hypotheses are unverified ([HAL](https://hal-ens-lyon.archives-ouvertes.fr/ensl-01310023)). Nothing found proves the project's actual statement, that a RN-built helper equals RU/RD/RZ including signed zeros, NaN, infinities, subnormals and overflow. That would be new work in any framework. The proof assistants also verify a model that someone typed, so they reproduce today's weakness (a hand copy) in a heavier form. Their value here is narrow: an independent derivation of the few mathematical lemmas (Fast2Sum exactness, the overflow boundary) that the SMT queries only check by brute force. Gappa is the wrong tool for the bit-exact claims, since it handles straight-line error bounds and lacks native infinity and NaN ([arXiv 2003.10623](https://arxiv.org/pdf/2003.10623)).

## The translator route: what it removes, what it adds

Precedent is strong. Alive, Alive-FP, LifeJacket and Alive2 all encode LLVM float semantics in SMT-LIB FP ([Alive-FP](https://people.cs.rutgers.edu/%7Esn349/papers/alive-fp-sas16.pdf), [LifeJacket](https://arxiv.org/pdf/1603.09290)), and Alive2 (MIT licensed, packaged in nixpkgs) already handles `fma`, `fabs`, `copysign`, `fcmp`, `bitcast` and the five rounding modes through the constrained intrinsics ([instr.cpp](https://raw.githubusercontent.com/AliveToolkit/alive2/master/ir/instr.cpp), [llvm2alive.cpp](https://raw.githubusercontent.com/AliveToolkit/alive2/master/llvm_util/llvm2alive.cpp)). rustc lowers `f64::mul_add` to `llvm.fma` and follows IEEE per RFC 3514 ([rustc intrinsic.rs](https://raw.githubusercontent.com/rust-lang/rust/master/compiler/rustc_codegen_llvm/src/intrinsic.rs), [RFC 3514](https://rust-lang.github.io/rfcs/3514-float-semantics.html)). The helpers are loop-free, so the optimized IR of each should contain only `fadd`, `fsub`, `fmul`, `llvm.fma`, `bitcast`, integer add/and/shift, `select`, `fcmp`, `fabs` and `copysign`. A translator for that subset can refuse any instruction outside it, and refuse `nuw`/`nsw`/`exact` flags and fast-math flags, so poison never needs modeling. That is a failure-early design, and it is a few hundred lines in LuaJIT.

Alive2 itself is a poor primary vehicle. It targets Z3 only, so the Bitwuzla and cvc5 cross-check would be lost, and its NaN model is nondeterministic (arithmetic may return an input payload or a canonical NaN) per its author's 2022-23 statement ([Discourse](https://discourse.llvm.org/t/semantics-of-nan/66729)). The nixpkgs package was first pinned to LLVM 18 in 2024 ([NGI Nix](https://ngi.nixos.org/project/Alive2)); the current version was not checked, so friction with rustc's newer LLVM is likely but unconfirmed. It has had semantic mismatches with LLVM, such as `frem` ([Optimuzz](https://prosys.kaist.ac.kr/optimuzz/posts/wrong-approximation-of-alive2/)). Its best use is as an independent second translator: if `alive-tv` accepts the same IR and a spec written with constrained intrinsics (an untested inference), agreement with the custom translator's verdict is evidence that neither mistranslated. Its fma-heavy 64-bit scalability is unknown.

A subtlety shapes the specification. LangRef makes the sign and payload of a NaN produced by FP math operations nondeterministic, while `bitcast`, `fneg`, `fabs` and `copysign` are bitwise ([LangRef change](https://llvm.googlesource.com/llvm-project/llvm/+/4b2a3a739bfc3a024fab53a072ec2191895007a2%5E)). SMT-LIB also has a single NaN, and the Stainless project notes the payload is not preserved ([Stainless](https://arxiv.org/html/2601.14059v1)). So an honest NaN claim is "result is a NaN exactly when IEEE says so", not "the same payload bits", unless the helper's NaN comes from a bitwise path. Proofs should state NaN cases that way. The claim "bit-exact including NaN" should not be made.

The trusted base differs by option as follows. The "current" row is the project's existing method.

| Option | Removes from the trusted base | Adds | Still trusted |
|---|---|---|---|
| Current hand model + anchors + 1,500 samples | none | none | the hand copy (checked only by anchors and samples), SymFPU semantics shared by both solvers, solver implementations, the spec text, rustc/LLVM backend faithfulness |
| Generated model from optimized IR (custom translator) | the hand copy and text anchors | the translator (small, rejects unknown instructions) | SymFPU, solvers, the spec, that IR semantics match the backend (not checked at all), and LLVM's NaN freedom |
| Plus Alive2 cross-check | nothing, but a second translator catches translator errors | Z3 and Alive2 code, an LLVM version pin | agreement is evidence, not proof |
| Kani harness over real Rust | the translator (replaced by Kani's MIR to CBMC) | CBMC float models with open bugs, an exact-integer reference as spec | same SAT/SMT FP core, MIR rather than optimized IR |
| Flocq or Lean restatement | reliance on the solvers for the checked lemmas | the human or AI model of the code and the model's fidelity | the proof kernel, the hand model |

No option removes the final gap. IR-level proof says nothing about the machine code the backend emits, such as the lowering of `llvm.fma` where hardware FMA is absent; the notes could not confirm that lowering from a primary source. Exhaustive or sampled testing of the built artifact on each target is the only check of that layer, and the report should name it as untested by proof.

## Solver soundness: two solvers help less than they appear to

Bitwuzla 0.9.1 and cvc5 1.4.2 are the right pair on performance: Bitwuzla solved all 527 SMT-COMP 2025 QF_BVFP benchmarks in 558 s of CPU and cvc5 also solved all 527 in 3,214 s, while the next solvers timed out on some ([SMT-COMP 2025](https://smt-comp.github.io/2025/results/qf_bvfp-single-query)). Independence is the problem. Bitwuzla bit-blasts through SymFPU, which it updated in 0.9.0 to fix `fp.div` encoding issues and in 0.9.1 to fix the `fp.min`/`fp.max` signed-zero case ([NEWS](https://raw.githubusercontent.com/bitwuzla/bitwuzla/main/NEWS.md)); cvc5 shares SymFPU, per unsourced background in the notes that was not verified. A SymFPU encoding bug would therefore pass both solvers. Fuzzing has found soundness bugs in Z3, cvc5 and Bitwuzla generally ([Octopus](https://dl.acm.org/doi/10.1145/3788862), [OpFuzz](https://arxiv.org/pdf/2004.08799)), but no FP-specific census and no checkable FP proof certificates were found. The project's existing controls (broken variants must return sat) guard against vacuous or wrongly-unsat models, not against a shared encoding error. Two cheap independent mitigations follow from the notes' inferences, both unsourced background and untested: run the smaller lemmas through Z3, which has its own FP bit-blaster, and cross-check each lemma on a toy format (for example a 3-bit significand) by exhaustive enumeration in Rust, which does not touch SymFPU. A third effect is performance. A 2026 metamorphic study found equivalent rewrites slowed Bitwuzla by up to 1.8x and cvc5 by up to 4.5x ([arXiv 2609.19735](https://arxiv.org/abs/2609.19735)); a generated model is a different formulation from the hand-tuned one, so it may be slower than today's seconds-to-70-minutes range.

## Ranked path and first experiment

The first-ranked option is the IR-to-SMT-LIB translator feeding the existing spec and both solvers. Its first experiment is deliberately small: monomorphize one helper (`round_sum::<Upward>`) behind a `#[no_mangle] extern "C"` wrapper in a test-only crate, emit LLVM IR at the project's release optimization level, and list the distinct opcodes and flags. If anything outside the expected subset appears, that finding alone reshapes the plan. Then write the translator in LuaJIT, produce QF_BVFP, and run four checks: the generated model against the 1,500 sampled outputs with inputs fixed; the generated model's verdict on the real property; a deliberately broken Rust source that must return sat; and a Bitwuzla equivalence query between the generated and hand models, which also measures whether the generated formulation is tractable. If the equivalence query is itself slow, drop it and rely on the first three, because the hand model can retire once the generated one reproduces its verdicts and controls. Success means unsat on both solvers for the true property, sat on every control, and a time within a small factor of the hand model.

Second, run the same IR through `alive-tv` for the helpers where it accepts them, as an independent translator, and add a Z3 pass and a reduced-format exhaustive enumeration as non-SymFPU oracles. Third, restate only the overflow boundary and Fast2Sum exactness in Flocq or Lean, treating Flean's AI-assisted provenance as unreviewed. Kani is last: it earns a place only as an extra differential on tiny kernels after CBMC's 2026-11 float fixes ship and Nix packaging exists; Verus, Creusot, Aeneas, Flux, KMIR and Gappa are not recommended for this use. The roughly 20 new shortcuts should then be written as lemmas against the generated models so each new helper costs one wrapper and one spec, not another hand copy.

For public claims, the strongest defensible sentence is of the form: "For all inputs, the optimized LLVM IR of helper H at revision R, as translated by tool T and checked by Bitwuzla 0.9.1 and cvc5 1.4.2, equals SMT-LIB `fp.add RTP`, with NaN results checked as NaN only; this does not cover the backend, and the SMT solvers share a floating-point encoding." Anything stronger would exceed what is shown.

## Conclusion

The research changes the question from "which verifier" to "which link in the chain is weakest". The choice among Rust verifiers is mostly settled by absence: none of them gives a directed-rounding spec, and the one that reaches real code, Kani, inherits CBMC bugs in exactly the operations the helpers use. The remaining weak links are the hand copy, which the translator removes, and the shared SymFPU encoding, which no tool in the notes removes and only an independent oracle can offset.

Two items stay open and are not upgraded here. Alive2's behavior on fma-heavy binary64 IR under the current nixpkgs LLVM, and the backend lowering of `llvm.fma` on targets without hardware FMA, are untested or unconfirmed, as are the Kani issue reproducers and the packaging absence. Several 2026 arXiv items in the underlying notes were seen only through search summaries and were left out of this report for that reason.

## Compiled helper checks, December 2026

The Linux x86-64 check builds a test copy of the pinned crate with release
optimization, one codegen unit, the musl target and x86-64-v3. Rust wrappers
keep the directed monomorphizations in the IR. The test copy exposes the
integer scaling helper and three projections of the private FMA decoder.
These exports never enter the library package.

```sh
ir=$(nix build --extra-experimental-features ca-derivations --no-link \
  --print-out-paths .#checks.x86_64-linux.ir)
cat "$ir/summary.txt"
```

The check compares the list of lemmas and the list of vector files with its
registry. It covers 48 lemma files at introduction. The 13 vector families
account for 39 directed lemmas. Two lemmas use the exact FMA decoder. The
remaining seven are the division range and the special and cell lemmas.
The range query checks the scaling arguments of the compiled division in
each mode. The cell query binds the actual scaling code to the cell inputs.
The additional division `.chain.smt2` query uses the cell specification.
The stronger division `.smt2` query asks for IEEE division directly.

The translator in `tools/ir` accepts a subset of valid optimized LLVM IR
from this compiler. It follows the reachable acyclic control flow and
preserves bit representations, including signed zeros. An arithmetic NaN
may have arbitrary NaN bits. The final comparison checks NaN class.
The translator propagates poison through the selected arm or incoming edge
and includes observed poison in the counterexample condition. Unrecognized
instructions, attributes and wrapper shapes fail the build. This relies on
the compiler producing valid IR and the backend implementing it faithfully.

### Reading the evidence

- The generated queries ask for a counterexample. A full proof needs
  `unsat`. The presence of a file, a successful parse or agreement on fixed
  inputs alone makes no universal claim. The existing lemma suite remains
  required by `./test`.
- The direct sum query hit the initial instruction budget. `sum.lua` instead
  compares the IR with the existing model, abstracting the same additions
  and subtractions on both sides. Each solver first checks that a NaN
  propagates through addition and that the sign comparisons on a nearest
  subtraction agree with comparisons of the operands. These facts are
  instantiated in the abstract query. Dropping NaN propagation must allow
  a counterexample for downward rounding. A final query checks that the
  equivalence and the existing lemma imply the generated property. The
  existing hand lemma itself remains a prerequisite in `checks.proofs`.
- Bitwuzla and cvc5 run the direct product, tiny sincos and far hypot queries.
  The tiny comparison uses the same domain as the original lemma. A signaling
  NaN outside it must refute the unguarded downward comparison. Those solvers and Z3
  check the sum links and FMA decoder field equivalences. The decoder
  results cover the sign, exponent and significand, with the existing
  arithmetic lemmas still needed to reason about the product.
- Z3 checks all 15,369 binary64 vectors using its native conversion to IEEE
  bits on non-NaN paths. The portable encoding instead relates fresh bits
  to the floating-point result. Bitwuzla checks the portable encoding for
  11 families. The two exp2 vector families use Z3 in this check and both
  original solvers in the hand-model suite. Z3 is a test-only dependency
  providing an additional floating-point implementation.
- For addition and multiplication, the small-format check specializes
  known constants and widths to three exponent bits and three bits of
  precision. A Rust integer oracle enumerates all 4,096 pairs per mode,
  including infinities, signed zeros and NaNs. Bitwuzla and Z3 check all
  24,576 cases. The reduced-format result does not generalize to binary64.
- A changed Rust step must give a counterexample in all three solvers.
  Other controls reject fast math and distinguish discarded poison from
  a selected invalid shift or an overflowing unsigned addition.

Other unrestricted properties and equivalences are emitted for further
solving. Keep the original proofs and controls until every replacement has
reproduced its verdict. Neither proof method covers backend lowering,
the software FMA implementation, or the upstream approximation bounds.
