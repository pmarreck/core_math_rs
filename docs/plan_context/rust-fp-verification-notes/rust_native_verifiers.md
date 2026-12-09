# Rust-native formal verification tools and IEEE 754 binary64 (f64) semantics, state as of 2026-12-09

Method note: most claims below come from GitHub issues, source files and docs read on 2026-12-09 through the `gh` CLI and WebFetch. "Verified in code/issues" means I read the cited file or issue; "docs claim" means a doc page said it. Things I did not find are marked "not found". Several issues cited were filed by AI-assisted bug hunting (the reports say so); their reproducers are concrete but I did not run them myself.

## 1. Which tools model f64 bit-precisely (IEEE with special values), as reals, or not at all?

### Takeaway
Bit-precise: Kani (via CBMC, with known unsound spots), Verus (new, IEEE SMT theory since 2026), ESBMC (via Kani GOTO or C, not a native Rust front end). Partial/limited: Creusot (Why3 `ieee_float`, RNE only, no NaN literals, no to_bits found), Crux-MIR (in progress, casts and intrinsics only recently added). Not at all or unrefined: Flux (floats are unrefined), Aeneas (floats unsupported), KMIR (floats "Not supported"), Prusti and hax (nothing found), MIRAI (archived). Of these only Kani, Verus and Creusot are realistic for the stated goal, and none is a clean fit.

### Cited Findings
- Kani docs: floats are supported but some operations are "over-approximated" (sin, cos, sqrt named); the page does not mention transmute or fma. — [Kani feature support](https://model-checking.github.io/kani/rust-feature-support.html)
- Kani intrinsics table: `fmaf64` and `fmaf32` Partial ("Results are overapproximated"); `sqrtf64` Partial; `copysignf64`, `floorf64`, `ceilf64`, `truncf64`, `roundf64` Yes; `fmul_fast`/`fdiv_fast` Partial; `frem_fast` No. `fabsf64` and `rintf64` are not listed there. — [Kani intrinsics](https://model-checking.github.io/kani/rust-feature-support/intrinsics.html)
- Kani is a front end onto CBMC's bit-precise IEEE model (bundled CBMC 6.11.0 in Kani 0.68.0, released 2026-09-16; latest release list: 0.65.0 2025-08-07, 0.66.0 2025-11-06, 0.67.0 2026-01-16, 0.68.0 2026-09-16). — [Kani releases (gh)](https://github.com/model-checking/kani/releases), [Kani issue 5168](https://github.com/model-checking/kani/issues/5168)
- Kani correctness bugs on floats found in 2026 and still OPEN as of 2026-12-09 (all relevant to trust in a Kani f64 proof):
  - NaN produced by arithmetic is modeled as signaling NaN `0x7ff0000000000001`, so Kani proves false properties about `to_bits()` of NaN results; `-x` on a constant NaN replaces the payload. — [kani#5080](https://github.com/model-checking/kani/issues/5080)
  - Float `%` returns wrong values (`7.0 % 2.0 == 0.0`) because CBMC's `floatbv_mod` implements `lhs-(lhs/rhs)*rhs`. — [kani#5013](https://github.com/model-checking/kani/issues/5013)
  - Constant-folded division misrounds false ties (`1.0 / 0.49999999999999994` gives `2.0`); default config, both operands constants after propagation. — [kani#5078](https://github.com/model-checking/kani/issues/5078)
  - With `--solver z3` (SMT backend, non-FPA encoding), correctly rounded `1.0 - 2^-54` fails; fixed in CBMC diffblue/cbmc#9395 (merged 2026-11-05) but not in any CBMC release, Kani main pins 6.11.0. The default SAT backend passes. — [kani#5168](https://github.com/model-checking/kani/issues/5168)
  - `f64::sqrt` is not correctly rounded in CBMC 6.11.0 (about 17% of random inputs differ, up to 0.75 ulp); fixed on CBMC develop (cbmc#9244, merged 2026-11-19), not released. — [kani#5247](https://github.com/model-checking/kani/issues/5247)
  - `mul_add` with an infinite addend, or `0*inf`, fails with a spurious "floating-point exception" check because CBMC's `fma` library model calls `feraiseexcept`. — [kani#5028](https://github.com/model-checking/kani/issues/5028)
  - `f16::NEG_INFINITY as i32` etc. is not saturated. — [kani#5084](https://github.com/model-checking/kani/issues/5084)
- Verus: f32/f64 types with uninterpreted arithmetic first merged 2025-08 (PR #1859); IEEE floating-point SMT theory support merged 2026-03-06 (PR #2229); `as` casts spec (#2224, 2026-03-05). — [verus PR 1859](https://github.com/verus-lang/verus/pull/1859), [PR 2229](https://github.com/verus-lang/verus/pull/2229) (via `gh search prs`)
- Verus builtin `IeeeFloat` trait has spec fns `ieee_add/sub/mul/div/eq/le/ge/lt/gt/neg/floor/ceil/round/round_ties_even/trunc/is_normal/is_subnormal/is_zero/is_infinite/is_nan/is_negative/is_positive`, with the comment "rounding modes: RNE unless otherwise specified"; casts: float-to-int RTZ, to-float RNE. — [verus builtin/src/lib.rs](https://github.com/verus-lang/verus/blob/main/source/builtin/src/lib.rs)
- Verus main encoding represents a float by its bit pattern (so `==` is bit equality), while `by(bit_vector)` uses SMT FloatingPoint terms; this mismatch was a soundness bug (NaN equality) fixed 2026-10-16 (PR #3207). Other 2026-10 fixes: float ops not parameterized by width (#3073 / PR #3285), float constant patterns used bit equality instead of IEEE `==` (#3194), panic on `is_nan_spec()` inside `by(bit_vector)` (#2281). — [verus#3180](https://github.com/verus-lang/verus/issues/3180), [#3073](https://github.com/verus-lang/verus/issues/3073), [#3194](https://github.com/verus-lang/verus/issues/3194)
- Verus vstd deliberately omits float axioms; `examples/float.rs` says projects should write their own axioms. Exec-mode `+`, `-`, `*` on f64 have `assume_specification`s via `add_ensures` etc., but "we do not assume that floating point types have obeys_*_spec() == true". — [vstd/std_specs/ops.rs](https://github.com/verus-lang/verus/blob/main/source/vstd/std_specs/ops.rs), [examples/float.rs](https://github.com/verus-lang/verus/blob/main/examples/float.rs)
- A different paper (Verus-based semidefinite programming) treats f64 as exact reals by axiom, explicitly "sidestepping" IEEE; this is a project-level choice, not a Verus feature. — [arXiv 2611.25174](https://arxiv.org/pdf/2611.25174)
- Creusot: scalar `f64` maps to Why3 `ieee_float.Float64`; prelude defines `add/sub/mul/div` as `Float64.add RNE ...`, `neg`, and `le/lt/ge/gt/eq/ne`. `f16`/`f128` are `todo!("unsupported")`. Float literal translation aborts with "NaN is not yet supported". — [prelude-generator/float.coma](https://github.com/creusot-rs/creusot/blob/master/prelude-generator/float.coma), [creusot/src/backend/ty.rs](https://github.com/creusot-rs/creusot/blob/master/creusot/src/backend/ty.rs), [creusot/src/translation/constant.rs](https://github.com/creusot-rs/creusot/blob/master/creusot/src/translation/constant.rs)
- Why3's `ieee_float` theory: user-facing part gives IEEE operations; internal axiomatization is only for provers without native float support; a separate `floating_point.mlw` defines rounding modes. — [Why3 stdlib ieee_float](https://why3.lri.fr/stdlib/ieee_float.html), [Debian source of ieee_float.mlw](https://sources.debian.org/src/why3/1.8.2-1/stdlib/ieee_float.mlw)
- Crux-MIR / crucible-mir: issue "Support cast operations involving primitive float types" said only trivial float casts worked, closed 2026-11-03; issue "Add custom overrides for floating-point intrinsics" (#1874) is OPEN (last updated 2026-08-10) and plans to split intrinsics into "full SMT solver support" (ceil, copysign, fabs, ...) and partial. — [crucible#1873](https://github.com/GaloisInc/crucible/issues/1873), [#1874](https://github.com/GaloisInc/crucible/issues/1874)
- Flux: floats are "unrefined" in Flux; `f32 as f64` was unsupported (`FloatToFloat`, issue 1667, closed 2026-06). So Flux cannot reason about f64 values. — [flux#1667](https://github.com/flux-rs/flux/issues/1667)
- Aeneas: `Error: unsupported floats` (open, 2026-11-21) when translating a Rust enum holding an f64 to Lean. — [aeneas#828](https://github.com/AeneasVerif/aeneas/issues/828)
- KMIR (K framework MIR semantics, in the verify-rust-std approved-tools list): feature checklist lists "Floating point | Not supported | float decoding and arithmetic not yet implemented"; "no passing float test". — [mir-semantics docs/feature-checklist.md](https://github.com/runtimeverification/mir-semantics/blob/master/docs/feature-checklist.md)
- ESBMC: reads Kani-generated CBMC GOTO binaries since v8.4 (`esbmc --binary`); has a bit-vector-based FP encoding plus optional native FP SMT sorts; open issue about NaN bit patterns changing through a float under native FP sorts (closed 2026-11-21). A native Rust front end: not found (the project page lists Python, Solidity, Kotlin/Java front ends). — [verify-rust-std ESBMC page](https://github.com/model-checking/verify-rust-std/blob/main/doc/src/tools/esbmc.md), [ESBMC site](https://esbmc.github.io/), [esbmc#10887](https://github.com/esbmc/esbmc/issues/10887)
- Prusti: no float-related issue found via `gh issue list --search float`. hax: no float issue found; hax proof libs exist for F*, Coq, Lean (a float model there: not found). RefinedRust, Gillian-Rust: no float support found (Gillian-Rust repo last pushed 2025-05-21).
- MIRAI (Facebook): repo archived, last push 2024-08-22. — [gh repo view facebookexperimental/MIRAI]
- Stainless (Scala, not Rust) added bit-accurate FP via Bitwuzla in 2026, showing the approach but not applicable to Rust. — [arXiv 2601.14059](https://arxiv.org/html/2601.14059v1)

### Inferences
- For the core_math_rs goal the realistic candidates are Kani (compiles actual Rust MIR to CBMC) and Verus (embeds ieee_* spec ops in SMT). Both route to a solver with an SMT FP theory or a bit-blasted FP, so both would sit on the same kind of encoding Bitwuzla/cvc5 already check, but with a much larger trusted translation layer that has had float soundness bugs in 2026.
- Because several of Kani's open issues are in CBMC's own library models (fma, sqrt, fmod) and constant folding, a Kani proof of an fma-based TwoProduct is only as good as CBMC 6.11.0's `fma` model, which Kani itself documents as over-approximated.

### Gaps
- No primary source found for Prusti, hax, RefinedRust or Gillian-Rust float status beyond absence of issues; treat as "not found", not "unsupported".
- Crux-MIR's current (Dec 2026) handling of `f64` add/mul is not confirmed from code; only that casts and intrinsics were being added in late 2026.

## 2. Which handle transmute / to_bits / from_bits (integer and float views)?

### Takeaway
Kani and Verus both handle to_bits/from_bits, but with open correctness caveats around NaN payloads. Creusot: `to_bits` not found. Others: not found or unsupported.

### Cited Findings
- Kani: `f64::from_bits(kani::any())` with a symbolic u64 works in reproducers (issue 5080 uses `kani::any()` bits then `to_bits()`); problem is NaN-result payloads: arithmetic NaNs are given signaling payload `0x7ff0000000000001`, and `neg` on a constant NaN rewrites the payload. For a directed-rounding helper that never returns a computed NaN's bits as a spec this matters only if the spec compares NaN bit patterns. — [kani#5080](https://github.com/model-checking/kani/issues/5080)
- Verus: spec function `f64_to_bits(*self)` in vstd; `FloatBitsProperties` gives `to_bits_spec`, `to_bits_abs_spec`, `is_sign_negative_spec`, `is_finite_spec`, `is_infinite_spec`, `is_nan_spec` defined from the bit pattern. A matching `from_bits` spec: not found in `vstd/float.rs` (grep for `from_bits` found nothing in that file). — [vstd/float.rs](https://github.com/verus-lang/verus/blob/main/source/vstd/float.rs)
- Verus issue 3073 shows `to_bits_spec` and `ieee_add` coexisting; bug was that f32 and f64 ops conflated widths, fixed 2026-10-21. — [verus#3073](https://github.com/verus-lang/verus/issues/3073)
- Creusot: grep of the repo for `to_bits` finds only `creusot/src/translation/*` and `prelude-generator/float.coma` matches in code listings, with no verified `f64::to_bits` spec found. Treat as not found. — [creusot code search (gh)](https://github.com/creusot-rs/creusot)

### Inferences
- Bit-stepping ("add 1 to the bit pattern to get the next double") is a plain u64 add after `to_bits`, which Kani handles natively and Verus can express via `to_bits_spec` plus a trusted `from_bits` axiom or exec spec. This is plausible but I did not test it.

### Gaps
- I did not run any harness; whether Verus exec-mode `f64::from_bits` has an `assume_specification` is not confirmed.
- Crux-MIR and KMIR transmute float handling: not found.

## 3. Which support fma / mul_add, and with what semantics?

### Takeaway
Only Kani demonstrably lowers `mul_add`, and it does so via CBMC's C library model, documented as over-approximated and currently producing a spurious failure on infinite/NaN cases. Verus, Creusot: no fma found. Crux-MIR: fma override was an old (2023) issue.

### Cited Findings
- Kani lowers `fmaf32`/`fmaf64` to C `fmaf`/`fma` (`codegen_simple_intrinsic!(Fma)`); intrinsics table says "Results are overapproximated". The only fma test is `tests/kani/Intrinsics/Math/Arith/fma.rs`, with concrete inputs 10.0, 4.0, 60.0 and a tolerance assertion. — [kani intrinsic.rs](https://github.com/model-checking/kani/blob/main/kani-compiler/src/codegen_cprover_gotoc/codegen/intrinsic.rs), [fma.rs test](https://github.com/model-checking/kani/blob/main/tests/kani/Intrinsics/Math/Arith/fma.rs)
- Kani issue 5028: the fma model raises FE_INVALID for `0*inf` and, as an over-approximation, whenever the addend is infinite, so "floating-point exception" check fails spuriously; the reporter suggests Kani call `__CPROVER_fma` directly. Open as of 2026-11-06. — [kani#5028](https://github.com/model-checking/kani/issues/5028)
- CBMC's own `sqrt` model uses `__CPROVER_fma` with `__CPROVER_rounding_mode` set to upward/downward to compare squares exactly, which shows `__CPROVER_fma` is a solver-level exact-fma builtin that honors the rounding mode. — [cbmc src/ansi-c/library/math.c](https://github.com/diffblue/cbmc/blob/develop/src/ansi-c/library/math.c)
- Crux (crucible-llvm): "Add overrides for `fma` and friends" issue closed 2023-12-11 (applies to LLVM front end); for crucible-mir fma override: not found. — [crucible#1154](https://github.com/GaloisInc/crucible/issues/1154)
- Verus builtin `IeeeFloat` has no `ieee_fma` method in the list I read (add, sub, mul, div, comparisons, neg, floor/ceil/round/trunc, classification). — [verus builtin lib.rs](https://github.com/verus-lang/verus/blob/main/source/builtin/src/lib.rs)

### Inferences
- A Verus proof about an fma-based TwoProduct would need either a trusted axiom or to express the exact product in integers; neither is built in.

### Gaps
- Verus `f64::mul_add` exec spec: only checked by grep (no hit for `mul_add` in vstd paths returned), not exhaustively.
- Creusot `mul_add`: grep found no hit.

## 4. Can a proof harness state a directed-rounding spec directly?

### Takeaway
Only at CBMC level, not from Rust. CBMC has `__CPROVER_rounding_mode` and `__CPROVER_fma`-style builtins, but I found no mechanism in Kani that exposes them to Rust harnesses. Verus and Creusot expose only RNE (plus RTZ for casts). So the spec for upward/downward/toward-zero must be written as a software reference (integer/bit-level), a trusted axiom, or by dropping to SMT-LIB / Why3 directly.

### Cited Findings
- CBMC manual: supports the four IEEE-754 rounding modes; default is to-nearest; stored in thread-local `__CPROVER_rounding_mode`; "users are strongly advised not to use this directly"; `fesetround` (POSIX) and `_controlfp` (Windows) are modeled. — [CBMC modeling floating point](https://diffblue.github.io/cbmc/cprover-manual/md_modeling-floating-point.html) (fetched copy: [doc/cprover-manual/modeling-floating-point.md](https://github.com/diffblue/cbmc/blob/develop/doc/cprover-manual/modeling-floating-point.md))
- Value encoding in CBMC's `fenv.c`: 0 nearest, 1 downward, 2 upward, 3 toward zero. — [cbmc fenv.c](https://github.com/diffblue/cbmc/blob/develop/src/ansi-c/library/fenv.c)
- Kani declares `__CPROVER_rounding_mode` as an int constant in its symbol environment initialized from the machine model (`mm.rounding_mode`), and has `codegen_round_to_integral` with an explicit `cbmc::RoundingMode`. Float arithmetic in Kani therefore reads the global mode, initially ToNearest. — [kani cprover_bindings/src/env.rs](https://github.com/model-checking/kani/blob/main/cprover_bindings/src/env.rs), [machine_model.rs](https://github.com/model-checking/kani/blob/main/cprover_bindings/src/machine_model.rs)
- A search of the Kani repo for `fesetround` found nothing, and no Kani test setting the rounding mode was found. Whether `extern "C" { fn fesetround(i32) -> i32; }` in a Kani harness would link to CBMC's model: not found, not tested.
- Kani contracts: `#[kani::requires]`, `#[kani::ensures(|result| ...)]`, `#[kani::proof_for_contract]`, `#[kani::stub_verified]`, `#[kani::recursion]`, `#[kani::panics_if]`; experimental, needs `-Z function-contracts`; page mentions no float restrictions. Stubbing (`#[kani::stub(orig, repl)]`) replaces a function with Rust code; both live in Rust, so a spec stub cannot itself use a directed-rounding operator. — [Kani contracts](https://model-checking.github.io/kani/reference/experimental/contracts.html)
- Verus: IEEE ops use RNE; casts use RTZ to integer, RNE to float; no rounding-mode parameter in the `IeeeFloat` trait. `by(bit_vector)` translates to SMT-LIB FloatingPoint terms, but the available operators are the ones above. — [verus builtin lib.rs](https://github.com/verus-lang/verus/blob/main/source/builtin/src/lib.rs)
- Creusot: prelude hard-codes `RNE`; the Why3 `ieee_float` library does provide `RTP`/`RTN`/`RTZ` rounding-mode values (Why3 `ieee_float`/`floating_point` docs), so a Creusot user could in principle write a logic function via Why3 `add RTP`, but Creusot's Rust-side API for it: not found. — [prelude-generator/float.coma](https://github.com/creusot-rs/creusot/blob/master/prelude-generator/float.coma), [Why3 ieee_float](https://why3.lri.fr/stdlib/ieee_float.html)

### Inferences
- The only path to a machine-checked `round_sum::<Upward>(a,b) == RTP(a+b)` spec from real Rust source is: (a) Kani with a hand-written exact-integer reference (e.g. compute the exact sum with u128 bit arithmetic) as the spec, or (b) Verus with `by(bit_vector)` and a trusted axiom, or (c) a Creusot extension that exposes Why3's `add RTP`. All three add translation-layer trust; the current hand-written QF_BVFP model has `fp.add RTP` directly as spec, which is a stronger oracle than any of them offers out of the box.
- The generics (`R::MODE` associated const) should monomorphize before MIR for Kani and Verus; I did not test that Verus accepts associated consts in verified generic code.

### Gaps
- No test or doc found showing how to set `__CPROVER_rounding_mode` from a Kani harness.
- Whether Verus `by(bit_vector)` accepts a non-RNE `fp.add` via any escape hatch: not found.

## 5. Maturity, maintenance, license, nixpkgs packaging

### Takeaway
Kani, Verus, Creusot, Flux, Prusti, hax, Aeneas, Charon and ESBMC are all actively pushed (commits within days of 2026-12-09). None of Kani, Verus, Creusot, Prusti, ESBMC, hax, Aeneas, SAW/Crux was found as a package in the nixpkgs checkout I queried; CBMC, Why3, Bitwuzla and cvc5 are.

### Cited Findings
- Last push dates read from `gh repo view` on 2026-12-09: Kani 2026-12-08 (Apache-2.0, ~3.9k stars, release 0.68.0 on 2026-09-16); Verus 2026-12-08 (MIT); Creusot 2026-12-09 (LGPL-2.1); Prusti 2026-12-09 (license reported as "other"; the last commit I saw was 2026-11-27); Flux 2026-12-05 (MIT); crucible 2026-12-01 (BSD-3); ESBMC 2026-12-09 (license "other"); hax 2026-12-08 (Apache-2.0); Aeneas 2026-12-09 (Apache-2.0); Charon 2026-12-09 (Apache-2.0); MIRAI archived (last push 2024-08-22). — [gh repo view output, github.com repos named above]
- nixpkgs check (local `nixpkgs` flake, evaluated 2026-12-09): `cbmc` 6.11.0, `why3` 1.8.2, `bitwuzla` 0.9.1, `cvc5` 1.4.2 resolve. Attribute names tried and NOT found: `kani`, `kani-verifier`, `cargo-kani`, `verus`, `verus-lang`, `creusot`, `prusti`, `esbmc`, `hax`, `charon`, `aeneas`, `mirai`, `saw`, `saw-script`, `crux`. (`flux` resolves to an unrelated 2013 package.) Caveat: my `nix search` over all packages did not complete, so absence is by attribute name only; the nixpkgs pin's date is not stated in the output. — local `nix eval nixpkgs#<attr>.version`
- Kani requires a pinned nightly Rust toolchain and bundles CBMC itself; toolchain-upgrade-failed issues recur (e.g. #5061 for nightly-2026-10-24). — [kani#5061](https://github.com/model-checking/kani/issues/5061)
- Verus is a rustc fork (its tree contains `rustc_mir_build`, `rustc_const_eval` copies) and uses Z3 by default plus other solvers. — [verus-lang/verus tree](https://github.com/verus-lang/verus)

### Inferences
- Under the project's Nix-required rule, Kani is the easiest to package conceptually (CBMC is already in nixpkgs, but Kani's pinned nightly and bundled CBMC fork-tools make it nontrivial); Verus and Creusot would need custom derivations. I did not verify any of this by building.
- Kani main still pins CBMC 6.11.0 whose float models have the known bugs above, so a Nix-built CBMC from develop would be needed to get the 2026-11 fixes (sqrt, SMT rounding).

### Gaps
- Exact nixpkgs commit/date of the queried flake; community overlays or flakes (e.g. third-party Kani/Verus flakes) were not searched.
- Creusot and Verus solver requirements (Why3 + Alt-Ergo/Z3/cvc5 versions needed for float goals) not confirmed.

## 6. verify-rust-std: accepted tools and float-related challenges

### Takeaway
The approved tools list contains ESBMC, Flux, Kani, KMIR, RAPx and VeriFast. The only float-related challenges are 11 (resolved: only absence of UB in `to_int_unchecked` and related, not arithmetic correctness) and 28 (open: flt2dec memory safety). No proof of f32/f64 arithmetic rounding correctness was found.

### Cited Findings
- Tools directory lists `esbmc.md, flux.md, kani.md, kmir.md, rapx.md, verifast.md`. — [verify-rust-std doc/src/tools](https://github.com/model-checking/verify-rust-std/tree/main/doc/src/tools)
- Challenge 11 "Safety of Methods for Numeric Primitive Types": Resolved; Part 3 is "Verify the absence of arithmetic overflow/underflow and undefined behavior in `to_int_unchecked` for `f16`, `f32`, `f64`, and `f128`." — [challenge 11](https://github.com/model-checking/verify-rust-std/blob/main/doc/src/challenges/0011-floats-ints.md), [Kani blog on it, 2024-12-02](https://model-checking.github.io/kani-verifier-blog/2024/12/02/safety-of-methods-for-numeric-primitive-types.html)
- Challenge 14 "Safety of Primitive Conversions": Resolved; covers float-to-integer conversion safety (no UB). — [challenge 14](https://github.com/model-checking/verify-rust-std/blob/main/doc/src/challenges/0014-convert-num.md)
- Challenge 28 "Verify float to decimal conversion module" (flt2dec): Open, start 2026/01/01, reward 5,000 USD; goal is well-encapsulation of unsafe code (`assume_init`, lifetime laundering), not numeric correctness. Several open PRs claim it with Kani (e.g. #596 "12 of 12 functions verified via Kani", #606, #760, #601). — [challenge 28](https://github.com/model-checking/verify-rust-std/blob/main/doc/src/challenges/0028-flt2dec.md), [PR search (gh)](https://github.com/model-checking/verify-rust-std/pulls)
- KMIR's checklist says `to_int_unchecked` is "parked" and no float test passes. — [mir-semantics feature-checklist.md](https://github.com/runtimeverification/mir-semantics/blob/master/docs/feature-checklist.md)
- Paper on the effort: "Lessons Learned So Far From a Community Effort to Verify the Rust Standard Library" (work-in-progress). — [arXiv 2510.01072](https://arxiv.org/pdf/2510.01072)

### Inferences
- The std-verification effort stresses safety, not functional correctness of floating-point rounding, so it gives no precedent for a proof like "equals a + b rounded toward +infinity".

### Gaps
- I did not read the Challenge 11 solution PRs to see how Kani treated floats there (only the challenge text).
- Whether any approved tool verifies `f64::next_up`/`next_down` or `copysign` behavior: not found.

## 7. Published examples of verifying floating-point Rust code; newer 2025-2026 entrants

### Takeaway
I found no published case study that proves bit-exact IEEE behavior of a Rust f64 routine with any of these tools. Closest: Kani's to_int_unchecked work, Verus' own float examples with user axioms, and Stainless (Scala) bit-accurate libm-style verification, which is the closest methodological analogue.

### Cited Findings
- Kani blog: numeric primitive safety, including f16/f32/f64/f128 `to_int_unchecked`, using macro-generated harnesses. — [Kani blog 2024-12-02](https://model-checking.github.io/kani-verifier-blog/2024/12/02/safety-of-methods-for-numeric-primitive-types.html)
- Kani blog: hifitime bugs found with Kani (time library, not float correctness). — [hifitime post](https://model-checking.github.io/kani-verifier-blog/2023/03/31/how-kani-helped-find-bugs-in-hifitime.html)
- Verus: `examples/float.rs` with user-supplied broadcast axioms for f64 add. — [examples/float.rs](https://github.com/verus-lang/verus/blob/main/examples/float.rs)
- Verus-based SDP paper, f64 as reals by axiom (not IEEE). — [arXiv 2611.25174](https://arxiv.org/pdf/2611.25174)
- Stainless FP paper (Gilot, Bergstrom, Darulova; Scala not Rust): bit-accurate FP via Bitwuzla, with a math-library case study reasoning about bit-level exponent operations; NaN payload is not preserved across SMT-LIB's single NaN. — [arXiv 2601.14059](https://arxiv.org/html/2601.14059v1), [Springer chapter](https://link.springer.com/chapter/10.1007/978-3-032-22749-2_1)
- Newer entrants touching MIR: KMIR (K semantics over Stable MIR, floats not supported), RAPx (unsafe-contract checker, no floats), Charon/Aeneas (LLBC extraction, floats unsupported), hax (extraction to F*/Coq/Lean). The Aeneas/Charon floats-unsupported evidence is issue 828 only. — [verify-rust-std tools](https://github.com/model-checking/verify-rust-std/tree/main/doc/src/tools), [aeneas#828](https://github.com/AeneasVerif/aeneas/issues/828)
- The Kani issues 5013/5028/5078/5080/5084/5168/5247 explicitly state they were found by AI agents comparing Rust docs against Kani, with a second agent trying to refute; methodology link given in the issues. This is an example of LLM-assisted verification-tool auditing, in 2026-10/11. — [kani#5080](https://github.com/model-checking/kani/issues/5080)
- LLM-assisted Rust verification papers (Verus proof synthesis etc.) touching floats: not found.

### Inferences
- The repeated finding that CBMC float models are wrong in edge cases (ties, NaN payload, sqrt, fma) is evidence that a Kani proof would need an independent control (for example, the existing Bitwuzla/cvc5 SMT model as cross-check), which matches the project's MFIC discipline.

### Gaps
- I did not search CAV/PLDI/POPL/OOPSLA/TACAS/ICSE 2025-2026 proceedings systematically; only arXiv hits that surfaced.
- Creusot/Why3 float case studies on Rust (as opposed to Frama-C/Why3 for C) were not found.
