# Proving the sinpi table indices

The pilot proves the five outputs of [indices](../../src/sinpi/sincosn.rs)
for every 32-bit input. Both binary64 sinpi and cospi use this helper.
The Rust rewrite keeps ordinary array indexing. LLVM can now see both
coarse indices are at most 32 and drops their bounds checks.

## What was checked

A turn has 4096 ticks. Casting an i32 to u32 preserves its residue modulo
4096. Fold the low 11 bits onto the nearest endpoint of a half turn. The
distance is 0 through 1024 inclusive. At the peak it is 1024, so the coarse
index must be 32 and the fine index must be zero. The complementary coarse
index is 32 minus the first. The two signs follow from the half turn and
the half turn shifted by a quarter turn.

* The [Rattle contract](../../tests/rattle/quadrant/src/main.rt) requires
  totality, the exact folded distance, complementary indices and both signs.
  Rattle at `e36d480ec3905cafe985665574a33b5cd3d78e05` on x86-64 Linux
  checked contracts, theorem, typing and a linked verdict. A fresh Bazel
  workspace rebuilt the checked logic and core theorem on December 29,
  2026. All 23 actions passed and the executable returned zero.
  No additional axiom or fallback was requested. Cost tracking was off.
  Changing 2048 to 2047 failed the distance proof. Using 2080 failed the
  proof that subtracting the coarse index from 32 is safe.
* The [fast check](../../tests/rattle/check.sh) compares the complete Rust
  function with the Rattle source after removing its postconditions and
  joining the opening brace. Bitwuzla and cvc5 compare two hand-written
  models of the old and new index arithmetic over all 32-bit patterns.
  A separate 64-bit identity checks the changed significand extraction and
  infinity test in both callers. Both solvers must find counterexamples
  to the altered models. The Rust unit test checks all 4096 residues with
  four choices of high bits. Its off-by-one control failed at tick 1024.
* Against CORE-MATH `441f0ee7`, the result and flag comparisons passed
  in all four modes for 12,813,717 sinpi rows and 12,791,004 cospi rows
  per mode and build. Hardware FMA and libm builds had identical digests.

Rattle checks its own program. Source comparison does not certify rustc
or the C implementation. The Rattle project's threat model documents
known soundness issues. The independent bit-vector checks and safe Rust
indexing remain important. This establishes an integer reduction property.
The floating-point approximations and the rounding decisions lie outside it.

## Checking the C cosine sign

The [C reproduction](sinpi-cosine-sign.md) shows why the contract checks
both signs. At CORE-MATH `441f0ee7`, the input `0x1.000007fffffffp+41`
reaches `sincosn` with `s = INT_MAX` on our build. Adding 1024 to compute
the cosine sign exceeds the signed range. This branch of `cr_sinpi`
discards the cosine. Moving the sign transition by one tick in a test
copy changed four signs per mode while every sine still matched MPFR.
The Rust helper first reduces the phase modulo 4096, so its addition
cannot exceed 5119.

## Speed check on December 29, 2026

The baseline was the same port with the previous index and significand code.
With the pinned Rust nightly, x86-64-v3 and a single codegen unit, optimized
musl IR had four calls to panic_bounds_check in each of the eight public
value paths before the change and zero afterward.

The index rewrite alone reduced instructions but hurt directed throughput.
The compiler had emitted a partial-register write for the 52-bit mask before
BZHI. Replacing the biased exponent by 1 via wrapping subtraction eliminated
that instruction sequence. The subtraction is exact modulo 2^64 even for
exponent zero. The following numbers include both changes.

On a Zen 2 CPU, the project's perf example used inputs in [-4, 4], 32,768
points, four repeats and five thread CPU samples. These are ranges of
candidate/baseline median ratios across both functions and all four modes.

| Fat LTO, one codegen unit | Throughput | Latency |
| --- | ---: | ---: |
| opt-level 3 | 0.594 to 0.971 | 0.964 to 0.989 |
| opt-level s | 0.599 to 0.973 | 0.971 to 0.991 |

Nearest sinpi accounted for the largest gain. This short screen on a shared
machine cannot settle a quiet-machine performance target or predict C speed.

## Reproduce

Run the source and solver checks with
`nix build --no-link -L .#checks.x86_64-linux.quadrant`. They also run in
`./test`. To independently rebuild Rattle's logic and core theorem, run
`bash tests/rattle/verdict.sh ../rattle` from this repository on Linux.
The expensive build uses a private Bazel workspace and the pinned sibling
revision. Inspect its action log, executable result and both negative
controls. The research toolchain is separate from the library build.
