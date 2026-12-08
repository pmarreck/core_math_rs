# Qualification notes

## Give-up inputs (2026-12-08)

The oracle at the pinned revision `4531625f` reports `aborts=26` for atan2 in
both FMA modes, all from `atan2.wc`, with matching digests
(`d830d580dc79ed2d`). They are 25 distinct input pairs: `atan2.wc` lists
`0x1.7fffffffffffdp-51,0x1.ffffffffffffap-1` twice. A report of the
same 25 pairs to core-math@inria.fr on 2026-12-07, against upstream master
`2a0cf1c8`, was rejected by the list (posting is reserved for subscribers);
the combined report waits in `atan2-upstream-report.md`. pow reports
`aborts=0`.

Upstream master was still `2a0cf1c8` on 2026-12-08. Between the pin and
master no C file of the 20 ported functions changed: `atan2.c` and `atan2.wc`
are identical. Master adds 344 hard-to-round cases to `pow.wc` (`f57ba128`),
fixes `sin.wc` (`42b1a900`) and adds a comment to `log2.wc`. Moving the pin
therefore changes only the oracle's inputs.

## Typed errors

(Since 2026-12-08, the 25 atan2 inputs are no longer errors: see "Known give-up
inputs" below. The typed error remains for an input nobody has found.)

- The C oracle protocol stays: the C build renames `exit`, and `eval` writes
  `BAILED` for an input on which the C gives up. The port must return an error
  on exactly those inputs.
- The baseline check accepted a port result of NaN on a `BAILED` input,
  because `BAILED` is itself a NaN and the comparison treats all NaNs as
  equal. The typed-error check requires the error explicitly.
- atan2 gives up in `tint_tod` before converting its 192-bit result `a`.
  The best available approximation is the rest of that conversion. A second
  oracle build whose `exit` returns lets the C finish the same conversion, so
  the approximation is checked against the C itself: by a unit test that calls
  the give-up path directly (`atan2::known::tests`), since no known input
  reaches it through the public functions.
- pow gives up at the end of `cr_pow`, where the C has no code after `exit`.
  Its approximation is the port's rounding of the last phase's result, checked
  by a unit test of that tail, because no known input reaches it.

## Known give-up inputs: a table checked against MPFR

The port returns the correctly rounded result on all 25 inputs, in
round-to-nearest, from a table (`src/atan2/known.rs`) consulted where the C
would give up (`accurate_or_known`), after the accurate path. The fast path is
untouched. The table also holds each result in the three directed modes, for
when atan2 gets modes, and answers for `y` negated (the C gives up on those
too, symmetrically).

Every value comes from MPFR (`mpfr_atan2`, 53 bits, binary64 exponent range,
`mpfr_subnormalize`), through the test-only program `tests/mpfr/atan2.c`.
`./test` builds it with Nix's `mpfr` and `gmp`, compares the table with it bit
for bit (25 inputs, and the same with `y` negated, times 4 modes: 200 results),
and requires the oracle harness to find MPFR's nearest result in the port on
every input the C gives up on (`mpfr_checked` equals `aborts`).

Of the 25 round-to-nearest results, 23 equal the approximation the C reaches
when it goes on past its give-up; the 2 that differ are the inputs just below
a midpoint (`low == 0x3ff`), which that conversion rounds down and MPFR rounds
up. The 5 inputs just above a midpoint (`low == 0x400`) agree. The harness
reports it as `continuing_differs=2`. The digest of the atan2 oracle-compare
line is unchanged by the table (`d830d580dc79ed2d`), because it counts the
give-up inputs as the C's give-up.

The controls: the table off by one ulp in a nearest and in a directed column
(caught by the MPFR comparison), the table bypassed (the harness reports the
give-ups as unproven against MPFR), and the give-up path itself, which the
oracle no longer reaches, held by the unit controls `atan2-unproven-unreported`
and `atan2-unproven-approximation`.

## Performance bar

The owner asked on 2026-12-08 that performance be at least as good as the
original. This plan first read that as at least as fast as CORE-MATH's C in
throughput and latency, on one and on twelve cores, with matching result
digests. The owner then settled it (2026-12-08, 08:40): up to 10% slower than
the C is reasonable, the README's earlier target. Every case meets that bar;
the largest gaps left are about 1% of latency (below).

## The 25 atan2 inputs in round-to-nearest

`tint_tod` gives up when the 192-bit result `a` lies within its error bound of
a double or of a midpoint, whatever the rounding mode. Classified by the low
11 bits of `a` after the 53 significant bits (2026-12-08):

| Case | Inputs | Round-to-nearest |
|---|---|---|
| `low == 0x000`, just above a double | 15 | decided: that double |
| `low == 0x7ff`, just below the next double | 3 | decided: that double |
| `low == 0x400`, just above a midpoint | 5 | undecided |
| `low == 0x3ff`, just below a midpoint | 2 | undecided |

Near a double, every value within the error bound rounds to that double to
nearest, so 18 of the 25 approximations are proven correctly rounded in the
only rounding mode Rust uses. The other 7 needed more precision, which MPFR
supplies. The port used to report all 25, as the C does; since 2026-12-08 it
answers all 25 from the table of "Known give-up inputs" above.

## Performance against the C (2026-12-08)

First full run, commit 75b6e36, on a loaded host (`.evidence/bench/`, not
tracked). Rust at opt-level 3 matched or beat the C in most cases; atan2 ran
at 0.70-0.88. Slower, with spreads small enough to trust: exp latency
1.08-1.15, cosh latency 1.04-1.09, tanh latency 1.04-1.07, pow latency
1.03-1.08. tanh throughput read 1.07-1.28, but interleaved runs show parity.

Cause found in the assembly: LLVM does integer operations on the bits of a
double in a general register and moves the value back, about three cycles
each way, where GCC stays in the vector register (`vpaddq`, `vandpd`).

- exp: the final `as_ldexp` add, and LLVM merging every return value in a
  general register, so even float results made the trip. The hot `exp` now
  takes 0x1p-54 < |x| < 708 and scales by a multiplication; `cr_exp`, the
  whole C function, takes everything else.
- cosh, sinh, tanh: the mask that clears `v0`'s fraction to make `t`. It is
  now cleared on `-v0` (`crate::neg_clear_fraction`): a value with no other
  use, which LLVM masks with `vandpd`. A first version used `floor` (one
  `vroundsd`, about four cycles); a second cleared `|v0|`, whose mask
  constant LLVM shared with that of `|x|` and loaded in the integer domain
  (see "Interleaved runs" below).

Interleaved A/B on one pinned CPU, five rounds, medians (ns):

| Case | Import | Now | C |
|---|---|---|---|
| exp latency | 14.1 | 12.9 | 13.4 |
| exp throughput | 4.43 | 4.77 | 5.11 |
| tanh latency | 33.6 | 32.3 | 32.0 |
| sinh latency | 23.0 | 22.5 | 22.65 |
| cosh latency | 21.5 | 21.1 | 20.5 |

exp trades throughput for latency: its multiplication costs about three more
operations than the import's integer add, and the benchmark's throughput loop
consumes results as integer bits, which favors the import. Only the
multiplication brings latency under the C in safe Rust, and throughput stays
ahead of the C.

Tried and rejected: the C's `noinline` on the accurate helpers of tanh, cosh
and sinh (no latency gain, 6-7% throughput loss for cosh and sinh); SSE2
intrinsics for `vpaddq` (calling them needs `unsafe` here, which the crate
forbids). SIMD does not apply: each call must keep the C's scalar operation
order.

pow: `is_exact` ran before its first rounding test, as in the C (which
restores the inexact flag there); it now runs after, so it is no longer a
call on every pow. Throughput 20.4 -> 19.75 ns against the C's 21.0;
latency unchanged.

Final full run, commit b9e56c8 (pin 2a0cf1c8), started at load 10 and ended
at load 75: latency spreads stayed small, some throughput spreads did not.
At opt-level 3 Rust is at or below the C everywhere except, as ratios on one
and twelve cores:

| Case | 1 core | 12 cores |
|---|---|---|
| pow latency | 1.03 | 1.03 |
| acosh latency | 1.02 | 1.02 |
| cosh latency | 1.02 | 1.02 |
| tanh latency | 1.02 | 1.01 |
| tan latency | 1.01 | 1.03 |
| atanh latency | 1.01 | 1.01 |
| atan throughput | 1.02 | 1.04 |

cos, sin and log2 latency read 1.00-1.04 with wider spreads.

### Interleaved runs (2026-12-08, morning)

A full run's single-core ratios move by a percent or two with the host's
load. Order-balanced interleaved runs on one pinned CPU are steadier: each
round runs the C and every Rust build forward, then backward, and a case's
figure is the mean, over four or five rounds, of each run's median sample.
The script is `target/bench/ab.sh` (not tracked). Between runs at different
loads a ratio still moves by up to about 1%.

- atan throughput: the C reads `c[(at >> 51) - 2030]` unchecked; the Rust
  index check cost a compare and a branch on every call. The 31 rows now sit
  in a 64-row table at `(at >> 51) & 63`: 10.09 ns against the C's 10.39
  (was 10.58), latency unchanged.
- Domains. A vector bitwise operation runs in the integer domain (`vpand`,
  `vpxor`) or the floating-point one (`vandpd`, `vxorpd`). On Zen 2 each
  crossing costs a cycle: a dependent chain of floating-point operations
  through one `and` took 5.11 ns per iteration with `vpand`, 4.59 with
  `vandpd` and 4.33 without the `and`. cosh, sinh, tanh, atanh and tan began
  their critical path with a `vpand` or `vpxor`, because LLVM took the
  domain from the move of the bits of `|x|` to a general register for the
  first comparison. A first comparison as a double fixes it ("Comparing as
  doubles" in `src/lib.rs`, fa90455). Comparing every test as a double cost
  8-16% of throughput in cosh, sinh and atanh, whose benchmark inputs make
  one branch unpredictable, so the later tests stay integer comparisons.
- The C's `noinline` on the accurate paths of cosh, sinh and tanh, tried
  again: no latency gain, throughput worse.

Latency against the C, one core, before (b677416) and after (fa90455 and
equivalent builds); the ranges span runs at different loads:

| Case | Before | After |
|---|---|---|
| cosh | +2.9 to +3.2% | +0.7 to +0.9% |
| sinh | -0.1 to +0.2% | -1.5 to -2.2% |
| tanh | +1.4 to +2.1% | +0.4 to +0.6% |
| atanh | +0.5 to +0.8% | -0.2 to -1.8% |
| tan | +1.2 to +1.4% | -0.0 to +1.3% |
| acosh | +0.6 to +0.9% | +0.6 to +1.0% |
| pow | -0.2% | -0.2 to +0.7% |

exp (-4.2%) and atan (-0.4%) latency are below the C. Throughput is below
the C in every case measured, except tan's, at parity (-1.1 to +0.1%).

The latency gaps that remain, 1% or less, have no structural cause found in
the port. The hot paths of cosh, tanh and acosh run the C's operations in
the C's order of dependence, with no domain crossing, general-register round
trip or memory access on the critical path that GCC's code lacks (cosh
stores `|x|` for its accurate path, off the critical path; acosh's check of
its 33-row table index is a predicted branch). What is left is LLVM's
scheduling. The same C compiled by Clang with the same flags has slower
latency than GCC's: cosh +4.0%, acosh +3.0%, tanh +1.3%, tan +17.6%, atanh
+0.1%.

Separately, on baseline x86-64 without SSE4.1, exp's `round_ties_even` can
lower to a call into the C library. That predates this work and is not
measured here.

### Full runs of the pinned commit (2026-12-08, late morning)

`./bm` on ba92d38, the commit ExNative pins, ran from 10:10 while a rebuild
of the check was also running on most of the same cores (load 10 to 36). Even
so, every case was within 2% of the C at opt-level 3, on one core and on 12,
with matching digests.

It ran again at 10:25 on d5f406e, whose code is identical to ba92d38 (only
the check's output changed), starting at load 8.5 (other work raised it to
21 by the end). At opt-level 3, the largest ratios to the C are 1.02: acosh
latency on one and 12 cores, sin throughput on one core, cos latency on 12.
49 of the 80 cases are below 1.00, atan2 is at 0.75 to 0.87, and every
digest matches. Both runs are within the 10% bar with a wide margin; the
raw samples are in `.evidence/bench/20261208-ba92d38-final.json` and
`20261208-d5f406e-quiet.json` (kept locally, not in the repository).

## A build without FMA (x86-64 baseline, 2026-12-08)

The owner asked for a comparison of a build without the FMA instruction,
with a one-pass review and no deep optimization. `./bm --cpu x86-64` builds
the C and the Rust for baseline x86-64 (no FMA, no SSE4.1). There the Rust
calls `libm::fma`, which with libm's default `arch` feature detects the FMA
instruction at run time and uses it through a function pointer (so this
host, which has FMA, runs it in hardware); the C calls glibc's `fma`, which
glibc also dispatches at run time.

At 24e8949, on one core, the Rust ran 1.0 to 2.4 times slower than its v3
build and mostly within 10% of the C at the same level, except exp (latency
1.39, throughput 1.47 of the C), sin (1.16, 1.11), asin and acos (about
1.10 latency).

The review found two out-of-line calls in the hot paths: `libm::fma` for
each fused multiply-add, and the C library's `rint` for `round_ties_even`
(baseline x86-64 has no rounding instruction). Removing the first means
compiling each function twice (with and without FMA) and choosing at run
time; that belongs with the rounding-mode foundations, which make every
function generic anyway. The second has an exact inline replacement,
`crate::round_ties_even`: below 2^52, adding and subtracting 2^52 rounds
|y| to an integer, ties to even, with `y`'s sign restored; it applies only
to x86-64 without SSE4.1, so the v3 build is unchanged. With it (ratios to
the C, one core):

| Function | Latency before | after | Throughput before | after |
| --- | --- | --- | --- | --- |
| exp | 1.39 | 1.07 | 1.47 | 0.99 |
| asin | 1.11 | 1.08 | 1.05 | 0.99 |
| acos | 1.10 | 1.07 | 1.01 | 0.93 |
| pow | 0.95 | 0.94 | 0.83 | 0.75 |
| sin | 1.16 | 1.18 | 1.11 | 1.15 |
| cos | 1.07 | 1.14 | 1.07 | 1.18 |

sin and cos lost: glibc's `rint` itself dispatches at run time to SSE4.1's
`roundsd` on this host, so the call cost one instruction there, and the
inline sequence is longer on their critical path. ExNative's programs link
musl, whose `rint` is software and out of line, where the inline sequence
should win everywhere; that was not measured. Raw results:
`.evidence/bench/20261208-24e8949-x86-64.json` and
`20261208-rte-x86-64.json` (kept locally).
