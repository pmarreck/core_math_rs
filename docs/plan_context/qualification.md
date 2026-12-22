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
nearest, so 18 of the 25 approximations are correctly rounded in the only
rounding mode Rust uses, if the C's error bound holds (an argument, not a
proof). The other 7 needed more precision, which MPFR supplies. The port used
to report all 25, as the C does; from 2026-12-08 it answered them from the
table of "Known give-up inputs" above, and since CORE-MATH revision b438e5e4
it answers them as the C now does, with y/x (that table is a test).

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

## Directed rounding modes against the C (2026-12-08, evening)

The bar (up to 10% slower than the C, throughput and latency, on one core and
on 12) had been met and measured for round-to-nearest only. `./bm --rounding
nearest,upward,downward,towardzero --status --functions exp` now times every
mode: the C runs under `fesetround` of the mode (checked with `fegetround`),
built with `-frounding-math` as the oracle builds it, against `exp_with::<mode>`,
with the result digests of C and Rust required equal per mode (they were, in
every run below). It also times the C at round-to-nearest with and without
`-frounding-math` (within 1% of each other: 13.1 and 13.0 ns latency, 5.3 and 5.2
ns throughput on 12 cores), and `exp_status::<mode>` against `exp_with::<mode>`.
Method as before (CORE-MATH's perf.sh): fixed-seed inputs of exp's domain,
reciprocal throughput and latency, 11 samples of 10^7 calls, CPUs pinned (one
core, and 12 physical cores), C and Rust timed in the same run, runs of the old
code and the new alternated. Machine: AMD Ryzen Threadripper 3990X, shared
with other projects' builds (load average 20 to 26 of 128 during the runs
below; 110 to 118 at the start of the day, when the first smoke run showed the
same gaps with spreads of 20 to 200%: unusable for decisions, usable for
spotting a 4x).

### Before

An earlier side measurement (exp 4.84 ns, `exp_with::<Upward>` 21.7 ns) was
right: with the C timed in those modes, `exp_with` in a directed mode was
**4.1 to 4.4 times** the C's throughput time (21.0 to 21.6 ns against 4.9 to
5.3 ns) and **1.9 to 2.0 times** its latency (24.4 to 26.1 ns against 12.8 to
12.9 ns), on one core and on 12, in all three directed modes. The C's directed
modes cost the same as its round-to-nearest (it rounds in hardware).

### Cause

Hardware counters (`perf stat`, user mode, one pinned core, 3 x 10^7 calls on
the benchmark's inputs) per call:

| | cycles | instructions | branch misses |
|---|---|---|---|
| C, nearest | 19.5 | 71.6 | 0.002 |
| C, upward (`-frounding-math`) | 19.5 | 71.6 | 0.002 |
| Rust `exp` (nearest) | 19.3 | 63.6 | 0.002 |
| Rust `exp_with::<Upward>`, before | 83.9 | 110.7 | 0.58 |

Two causes, in this order:

1. **The rounding test.** `round_sum::<Upward>` (twice per call, for `ub`
   and `lb`) computes TwoSum's error, tests finiteness and zero, and steps to
   the neighboring double on the sign of the error. That sign is random, so
   the branch mispredicts about half the time (0.58 mispredictions per call, 12
   or more cycles), and the chain of dependent additions is long.
2. **The accurate path.** About 0.3% of the calls (the same share as the C's:
   exp(x) within a thousandth of an ulp of a double) reach it. Emulating the C's
   directed arithmetic operation by operation costs 2400 cycles and 39
   mispredictions per call (2157 instructions), against 70 cycles for the
   round-to-nearest path: at 0.3% that is 7 cycles per call, a third of the
   budget.

Disassembly agrees: the fast path of `exp_upward` was 155 instructions with 26
branches, `exp` is 71 instructions. Not suspects after all: the `#[inline(never)]`
per-mode functions (a call and a return per call, predicted) and `is_finite`
(a few instructions).

### What changed (no result changes)

- `round_pair` (`src/rounding/biased.rs`): the fast path's rounding test, in
  the same two additions as round-to-nearest. Directed upward, up(v) = RN(v +
  h) for v off the grid of doubles, h being half the gap (2^-53 in [1, 2)):
  adding h (or subtracting it, downward and toward zero) to the tail turns
  the directed rounding into the nearest one, and no error term, no sign test and no
  branch on a random bit is needed. `fh + (fl + h + e)` and `fh + (fl + h - e)`
  agreeing means no double lies in the interval, and that double is the result
  for every value in it. `e` is the C's error bound widened by a quarter, which covers the C's own
  directed roundings of `fl +/- e`, so that a result `round_pair` gives is the one
  the C's test gives; where it declines (a few in a thousand, plus `fh` within
  2^-11 of the end of [1, 2)), the code runs the C's own test as before. The
  unit tests compare it with the exact value on 700 000 inputs per mode,
  including values placed within `1.5 e` of a double and of a midpoint. `fh`
  is always in [1, 2) in exp (it is 2^(i/4096) for an i below 4096), the
  range `round_pair` works in; an `fh` of another binade would be scaled by a
  power of two first.
- The accurate path in a directed mode first evaluates the C's double-double
  in round-to-nearest arithmetic (70 cycles) and rounds it by the sign of its
  tail (the exact error of `fh + fl`, from `fasttwosum`), when the tail is at
  least 2^-84; below that (exp(x) within 2^-84 of a double: 2^-31 of the
  arguments, and all of CORE-MATH's hardest cases, which `exp` once mis-rounded
  with nearest intermediates) it emulates the C operation by operation as
  before. The double-doubles of the two evaluations differ by at most 2^-102
  relative over 2 x 10^7 arguments (so 2^-84 leaves a margin of 2^18), and the
  results are equal wherever the stage answers on 6 x 10^7 argument and mode
  pairs (`staged_at_scale`, run on request). 2400 cycles became about 100.
  The shortcut has since been removed. See “Accurate exponential paths” below.
- `exp` (nearest) is the same code: the disassembly of `exp` is identical
  instruction for instruction before and after (only the addresses of the
  jumps differ), and `as_exp_accurate`, the nearest accurate path, has the
  same 206 instructions with two registers renamed.

### After

Medians of three alternated runs (spread of the three medians in brackets), ns
per call, x86-64-v3, opt-level 3, load average 21 to 26, `exp`:

| config, mode | C (rounding-math) | Rust before | Rust after | after / C |
|---|---|---|---|---|
| 12 cores, latency, nearest | 13.14 | 12.98 | 12.99 | 0.99 |
| 12 cores, latency, upward | 12.96 | 26.05 | 12.83 | 0.99 |
| 12 cores, latency, downward | 12.93 | 25.19 | 12.79 | 0.99 |
| 12 cores, latency, toward zero | 12.94 | 24.71 | 12.88 | 1.00 |
| 12 cores, throughput, nearest | 5.26 | 5.18 | 4.99 | 0.95 |
| 12 cores, throughput, upward | 4.97 (4.97-5.26) | 21.26 | 5.50 | 1.11 |
| 12 cores, throughput, downward | 5.22 | 21.57 | 5.41 | 1.04 |
| 12 cores, throughput, toward zero | 5.25 | 21.52 | 5.65 | 1.08 |
| 1 core, latency, nearest / upward / downward / toward zero | 12.94 / 12.86 / 12.84 / 12.87 | 12.84 / 25.81 / 25.10 / 24.38 | 12.96 / 12.74 / 12.74 / 12.79 | 1.00 / 0.99 / 0.99 / 0.99 |
| 1 core, throughput, nearest | 5.04 | 4.73 | 4.75 | 0.94 |
| 1 core, throughput, upward / downward / toward zero | 4.95 / 4.95 / 4.92 | 21.11 / 21.03 / 21.18 | 5.39 / 5.39 / 5.38 | 1.09 / 1.09 / 1.09 |

Latency is at the C's in every mode. Throughput is 4% to 11% over the C's
in the directed modes (4.3 times before): within the bar in 7 of 8 cases and
11% on 12 cores upward, where the C's own three medians range from 4.97 to 5.26 ns
(the other two C modes read 5.2), so that case is inside the measurement's own
spread. By cycles per call (`perf stat`): C 19.5, Rust nearest 19.3,
Rust upward 21.7 (71.8 instructions). The directed fast path still has about 8
more instructions than `exp`: the two comparisons that keep `fh` away from the
ends of [1, 2) and the extra additions of the biased interval. On the baseline x86-64 build
(`./bm --cpu x86-64`, `libm::fma`, load 14 to 16) round-to-nearest is as it was
(throughput 0.98 to 0.99, latency 1.04 to 1.06 of the C, as in the section below),
and the directed modes went from 3.3 times to 1.09 to 1.16 times the C's
throughput and from 1.8 to 1.9 times to 1.03 to 1.04 times its latency.
So the 10% bar is met at latency in every case and at throughput in five of
the six directed cases on x86-64-v3 (the sixth is 11%, inside the C's own
spread); on the baseline build throughput is 1.09 to 1.16 (the 1.12 and 1.16
are over). The throughput of the directed modes is at the edge of the bar,
and what is left is the extra instructions above; whether to spend more
effort there is a choice for the owner. Raw samples are kept locally, not in the
repository (`.evidence/bench/before-N.json`, `after-N.json`,
`before-x86-64.json`, `after-x86-64.json`).

### The status

`exp_status::<mode>` against `exp_with::<mode>`, same runs: latency +0% to
+4% (13.2 against 12.8 ns), throughput **+44% to +48%** (7.8 against 5.4 ns
in a directed mode, 7.0 against 4.8 ns in round-to-nearest), in every mode
alike. The status is computed from the argument and the result with several
data-dependent branches (`flags` in `src/exp/status.rs`); the C has no
counterpart to time (its flags come from the hardware). It is not on the
10% bar, but it is the largest remaining cost of a directed-mode call that
asks for flags; a branchless `flags` is the next step if that matters.

### A fast directed mode that is not correctly rounded

Prototyped, not public (the patch is kept locally): the fast path's
double-double rounded in the mode with no rounding test and no accurate
path, in two forms: **(a)** the interval trick above with no test
(`fh + (fl + h)` upward, `fh + (fl - h)` downward and toward zero), and **(b)**
`round_sum::<R>(fh, fl)`, the exact directed sum of the double-double, which also
handles the edges of the binade.

Speed (one pinned core, same inputs; load 12; ns per call, median of 11):

| | throughput | latency |
|---|---|---|
| `exp` (nearest) | 4.69 | 12.84 |
| `exp_with::<Upward>` (correctly rounded, now) | 5.32 | 12.65 |
| (a) no test | 3.93 | 12.39 |
| (b) TwoSum, no test | 16.5 | 21.2 |

So the most a user could gain is 26% of throughput (3.93 against 5.32 ns,
about 17 cycles against 22) and 2% of latency, and only with the trick above;
the obvious implementation (b) is 3 times slower than what now ships.

How often the result differs from the correctly rounded one (the
reference being `exp_with`, bit-identical to the C in the mode on the
oracle's inputs):

| inputs | (a) upward / downward | (b) upward / downward |
|---|---|---|
| CORE-MATH's worst cases for exp (1 129 422) | 286 863 / 293 006 (25%) | 237 956 / 237 564 (21%) |
| 2 x 10^8 random in [-745, 709] | 18 866 / 18 892 (1 in 10 600) | 6 989 / 7 050 (1 in 28 600) |
| 2 x 10^8 random doubles, any exponent | 960 520 / 1 011 835 (0.5%) | 104 / 97 |
| 16 special values (0, infinities, NaN, limits, 2^-54) | 0 | 0 |

Toward zero equals downward for exp (its results are positive); round-to-nearest
is identical in all of them. Where it differs, it is off by one unit in the last
place, on the wrong side. The speed gain is a quarter of throughput and the
price is a wrong last bit in about 1 call in 10 000 (about 1 in 28 000 with
the exact sum, which is 3 times slower), and for a quarter of the worst cases.
Whether that is a significant trade-off for users to choose by a mode is for
the owner to decide; this data says the gain is small and the cost, for
anyone who wants correct rounding in directed modes (interval arithmetic,
reproducibility), is the reason the mode exists.

## sin in the directed modes (2026-12-08, night)

`sin_with::<mode>` and `sin_status::<mode>` against the C under `fesetround`
(`./bm --functions sin --rounding nearest,upward,downward,towardzero --status`,
inputs in [-pi, pi], 11 samples of 10^7 calls, one core and 12 physical cores,
x86-64-v3, load average 23 to 48, three runs, each run's medians). A first form
of the rounding test (TwoSum of `fh + fl`, then a step on the sign of its
error: exact for any `fh`, `fl`) was 28 to 30% over the C's latency, since its
dependent chain is five operations longer than the C's two additions. The form
kept is the biased interval of exp's `round_pair`, with the half gap taken from
the exponent of `fh` (computed early) and the binade of the result checked
afterwards on the integer side, off the data path; it declines (and the exact
form runs) where the sum leaves the binade of `fh`, about 1 in 20 arguments here.

| case (ratio to the C in `fesetround`) | run 1 | run 2 | run 3 |
|---|---|---|---|
| latency, directed, 1 and 12 cores | 0.98 to 1.00 | 0.91 to 1.00 | 0.93 to 1.01 |
| throughput, directed, 1 core | 1.04 to 1.05 | 1.04 | 1.00 to 1.04 |
| throughput, directed, 12 cores | 1.04 to 1.09 | 1.02 to 1.13 | 1.01 to 1.10 |

The 1.09 to 1.13 are the cases where the C's own medians moved by 5 to 10% between
the modes within a run (load from other jobs); the same mode in other runs reads
1.02 to 1.05. Round-to-nearest `sin` is 1.00 to 1.04 of the C's. `sin_status` costs
0 to 3% over `sin_with` in latency and 3 to 15% in throughput. Raw samples are
kept locally, not in the repository.

Correctness: the accurate paths are integer arithmetic up to their last addition
(`u128_tod`), which is `round_sum::<R>`, and the double-double operations of the
small-argument path (2^-26 < |x| < 2^-16), all through the helpers (every product is
at least 2^-52, far above the 2^-969 limit). |x| < 2^-26 (products far below the limit) is decided exactly: the result is
`x` or its neighbor toward zero. `sin` and `sin_large` have the same instructions
as before (x86-64-v3 disassembly, label names aside); `sin_large_accurate` has the same
instructions with four of them in another order.

## log in the directed rounding modes (2026-12-08, night)

`log_with::<R>` and `log_status::<R>` equal CORE-MATH's `cr_log` run under
`fesetround` of each mode, result and flags, on 14 271 444 inputs per mode
(worst cases, special values, random), in the FMA run and the `libm::fma` run
with the same digests, and `log` (nearest) is the same code as before.

- The accurate path of `cr_log` is exact integer arithmetic (`dint`); its only
  operation that follows the hardware mode is the last sum of `dint_tod`
  (`r + rd`, which the C always takes to be inexact). In a directed mode that
  one sum is `round_sum::<R>`; a product limit does not arise (no products
  there, and the final multiplication by a power of two is exact for the
  normal results `log` has: |log x| is between 2^-53 and 745). The two fast
  paths compute in round-to-nearest, as exp's does, with the C's rounding test
  made in the mode.
- That test is `round_pair_scaled` (`src/rounding/scaled.rs`), `round_pair`
  for a result of any binade and sign (`fh` of `log` is any double, and `fl`
  is not small next to its gap): the half gap comes from the exponent of `fh`,
  and the requirement that the answer lies in the binade of `fh` and is not
  its power of two is checked on the answer, with one subtraction and one
  comparison. Where it cannot answer (1 call in 10 000) the C's own test runs
  with `round_sum`, then the accurate path (about 1 call in 4400 reaches it,
  in every mode). Unit tests compare it with the exact value on 200 000
  inputs per mode, among them values placed within `1.5 eps` of a double and
  of a midpoint, and two controls remove each half of the answer check.
- `log(1)` is +0 in every mode (the C returns it before any arithmetic, so
  downward does not give -0). `log` never overflows or underflows and is
  inexact for every positive finite argument but 1.

### Speed

Medians of three runs (spread between runs in brackets), ns per call, `./bm`
under the shared lock, x86-64-v3, opt-level 3, load average 24 to 37 (a busy
shared machine: the spread of single samples is 1% to 90%, so differences of a
few percent are not resolved):

| | C (rounding-math) | Rust `log_with` | ratio | `log_status` / `log_with` |
|---|---|---|---|---|
| 12 cores, latency, upward | 17.96 (17.86-19.26) | 17.30 (17.22-18.65) | 0.96 | 1.01 |
| 12 cores, latency, downward | 17.89 (17.88-18.71) | 17.34 (17.33-18.05) | 0.97 | 1.00 |
| 12 cores, latency, toward zero | 17.99 (17.92-18.00) | 17.58 (17.58-17.77) | 0.98 | 1.02 |
| 12 cores, throughput, upward | 6.27 (5.81-7.70) | 8.39 (7.37-9.16) | 1.34 | 1.2 |
| 12 cores, throughput, downward | 5.84 (5.81-7.15) | 7.66 (7.54-8.67) | 1.31 | 1.2 |
| 12 cores, throughput, toward zero | 5.88 (5.84-6.49) | 7.97 (7.71-9.21) | 1.36 | 1.2 |

One core gives the same picture (latency 0.95 to 0.99, throughput 1.29 to
1.34). Latency meets the bar of 10%; **throughput does not**: a directed mode
costs about a third more than the C's, against exp's 0% after its speed work.
The cost is the work `log` has that `exp` does not: the half gap and the
binade of the answer come from `fh`, which is any double, by integer
operations and moves between the integer and floating-point registers (about
12 instructions more in a path of 95). Removing the binade check alone gave
about 1.11 and a constant half gap about 1.15 in single-core runs, so no one
part dominates. Latency stays at parity because the sums with the half gap
run beside the evaluation of `fl`, not after it. An idea not tried: take the
half gap from floating-point operations on `fh` (`fh * (1 + 0.75 * 2^-52) - fh`
is its gap for every `fh`), which avoids the moves.

### Closing the throughput gap of log (2026-12-09)

Hardware counters (`perf stat`, one core, 1.2 x 10^8 calls of `perf log
throughput`, instructions and cycles per call; the instruction counts are exact,
and IPC is the same, about 3.2, in every mode, so the cost is the instruction
count):

| | instructions | cycles |
|---|---|---|
| `log` (nearest) | 71.8 | 22.5 |
| `log_with::<Upward>`, `#[inline(never)]` (before) | 90.9 | 28.8 |
| the same with the rounding test replaced by the plain one (the structure alone) | 75.6 | 24.1 |
| `log_with::<Upward>`, `#[inline]` (now) | 83.0 | 27.1 |
| `log_with::<Downward>` / `TowardZero`, now | 85.0 / 86.0 | 27.3 / 26.9 |

Branch mispredictions are the same, 0.002 per call, in all of them: the test
does not mispredict, it is about 11 instructions (the half gap from the
exponent of `fh`, two more sums, the check of the answer). The call of the
separate function, which `log` does not pay because the compiler inlines it
into a caller's loop, was 7 of the 28.8 cycles; the directed functions are
now `#[inline]` and a caller using one mode gets the body in its loop (the C
is in another translation unit and pays the call).

Tried and not kept: the half gap from floating-point operations (`fh +
fh * 0.75 * 2^-52` rounds to the next double above `fh`, so the difference is
the gap, for every `fh` including the last double of a binade), which
avoids the move to the integer registers. It needs a fused multiply-add to be
exact in one rounding (or a multiplication, an addition and a subtraction), a
sign for each mode and a second probe for the check of the answer (one probe
cannot tell a power of two at the bottom of the binade from one at the top), so
it costs as many instructions as the integer version. A check of the answer by
margin on `fh` alone (refuse when its mantissa is within 2^43 units of an end)
is about as many instructions and refuses 1 call in 128.

Speed, medians of the three runs of `./bm` under the shared lock, ns per call;
the runs were at load 43 to 48, 22 to 26 and 88 (the second is the one that is
not dominated by other jobs; the others spread by 30% to 60%):

| | C (rounding-math) | Rust `log_with` | ratio | `log_status` |
|---|---|---|---|---|
| 12 cores, throughput, upward (run at load 22) | 5.72 | 6.85 | 1.20 | 7.55 |
| 12 cores, throughput, downward | 5.72 | 6.84 | 1.20 | 7.62 |
| 12 cores, throughput, toward zero | 5.72 | 6.74 | 1.18 | 7.82 |
| 12 cores, latency, any directed mode | 17.5 to 17.6 | 16.5 | 0.94 | |

Before: 1.31 to 1.36. After: 1.18 to 1.20, which is still above the bar of
1.10. What remains is about 11 instructions in 83 (13%) that the C does not
have: the C's test is four additions in the mode, and ours also needs the
binade of `fh` and a check that the answer stays in it, which are integer
operations and moves between the register files. That is the floor of this
design; a design with a fixed binade (exp's [1, 2)) has no such work, but log's
result is any double.

## One scaled rounding test for log and sin (2026-12-09)

log and sin each had a copy of the same idea: test the double-double `fh + fl`
against the mode with the interval moved half a gap, the half gap taken from
the exponent of `fh`. Both now call `round_pair_scaled`
(`src/rounding/scaled.rs`, contract in its documentation), and sin's copy
(`decide_fast`) is gone; sin keeps its exact fallback (`decide_exact`, a TwoSum)
for the arguments where the helper declines, and log keeps the C's own test.

Unit tests of the helper (`src/rounding/scaled/tests.rs`), all against the
exact sum rounded by integer arithmetic: every binade from 2^-969 to the
largest, both signs, the power of two and the doubles next to it and next to
the top of the binade, a tail placed on the grid, on a midpoint and within
`eps` of either, with the bounds of log and sin; the answer refused for a
result that leaves the binade or lands on its power of two (and in
overflow); the answer `None` for a zero, a subnormal, anything below 2^-970,
an infinity and a NaN. Mutation checks: removing the `- 1` of the answer
check, or the `eps / 4` widening, fails them.

### Which formulation

Two formulations of the answer check were measured in both functions, in
instructions per call (`perf stat`, exact; one core, throughput):

| | log up / down / toward zero | sin up / down / toward zero |
|---|---|---|
| before (log's helper, sin's own copy) | 83.4 / 85.4 / 86.4 | 104.8 / 106.8 / 109.8 |
| sin's form for both (xor and shift for the binade, margin of 4 on the fraction) | 85.4 / 87.4 / 90.4 | 105.8 / 107.8 / 110.8 |
| **log's form for both (kept)** | 83.4 / 85.4 / 86.4 | 101.8 / 103.8 / 104.8 |

log's form (one subtraction and one unsigned comparison of the answer against
the sign and exponent of `fh`) is the smaller in both, so it is the shared
one: log is unchanged, sin saves 3 to 5 instructions per call. The results do
not change: `perf`'s digests of all 20 functions in nearest, and of exp, log
and sin in the four modes with and without status, are identical before and
after (20 000 inputs each); `log`, `sin`, `sin_large`, `cr_log_accurate` and
`sin_large_accurate` are the same instructions at x86-64-v3 (disassembly of the
library, label names aside), and the directed sin functions are 3 to 5
instructions shorter.

### Speed, before and after

`./bm --functions log --rounding nearest,upward,downward,towardzero`, the same
for sin, under the shared lock, 11 samples, three runs each, median of the
runs' medians (range of the three in brackets), ns per call, x86-64-v3,
opt-level 3. The machine was shared and loaded in every run (load average at
the start of the runs 15 to 84 before, 25 to 126 after), so these are noisy:
the C's own medians moved by up to 30% between runs.

| ratio to the C under `fesetround` | log before | log after | sin before | sin after |
|---|---|---|---|---|
| 1 core, throughput, upward | 1.20 (1.19-1.81) | 1.18 (1.15-1.19) | 1.01 (0.87-1.04) | 1.03 (1.03-1.03) |
| 1 core, throughput, downward | 1.20 (0.72-1.20) | 1.15 (0.98-1.21) | 1.10 (1.05-1.13) | 1.01 (1.01-1.02) |
| 1 core, throughput, toward zero | 1.18 (1.17-1.19) | 1.18 (1.18-1.25) | 1.04 (1.04-1.14) | 1.03 (0.89-1.03) |
| 12 cores, throughput, upward | 1.19 (1.19-1.21) | 1.11 (1.10-1.17) | 1.08 (1.04-1.09) | 1.08 (1.02-1.11) |
| 12 cores, throughput, downward | 1.14 (1.10-1.19) | 1.13 (1.07-1.16) | 1.10 (1.04-1.12) | 1.01 (1.01-1.02) |
| 12 cores, throughput, toward zero | 1.14 (1.05-1.16) | 1.24 (1.22-1.34) | 1.10 (1.04-1.11) | 1.06 (1.02-1.07) |
| latency, 1 and 12 cores, any directed mode | 0.93 to 0.95 | 0.93 to 0.95 | 0.98 to 1.01 | 0.98 to 1.02 |

Read plainly: log's code is the same instruction for instruction, so its
numbers are the same within the noise (1 core 1.15 to 1.20 before and after,
the run-to-run differences above are the machine). sin's 3 to 5 instructions
fewer show as at most a few percent, inside the noise too; sin stays at
1.01 to 1.08 in throughput and 1.0 in latency. The 12-core log toward-zero
after (1.24) and upward (1.11) are the loaded runs, not a change.

### The open question: why log is at 1.18 and sin is not

log cannot reach the bar of 1.10 with the shared helper, because the two
functions differ in what bounds their throughput, not in the test. Per call
(`perf stat`, one core, exact instruction counts; ns per call from the one-core
throughput medians of the runs above, the C built with `-frounding-math`):

| | instructions | over nearest | ns | instructions per ns |
|---|---|---|---|---|
| log, C (any mode) | 75.3 | | 5.8 | 12.9 |
| log, Rust nearest | 64.3 | | 5.5 | 11.7 |
| log, Rust directed | 83.4 to 86.4 | +19 to +22 | 6.9 | 12.0 to 12.6 |
| sin, C (any mode) | 90.8 | | 9.1 | 10.0 |
| sin, Rust nearest | 87.6 | | 9.5 | 9.2 |
| sin, Rust directed | 101.8 to 104.8 | +14 to +17 | 9.2 to 9.3 | 11.0 to 11.3 |

(Cycle counts under this load were not reliable: the same binary read 27 to 34
cycles per call in two runs, so IPC is not quoted.)

The test adds 14 to 22 instructions to both: the exponent of `fh` to the
integer registers and back (a move, a mask, a subtraction, a move), the sign of
the mode, two more sums (`shift +- w`), and the check of the answer (a move,
a mask, a subtraction, a comparison). log's `fh` is not in a fixed binade, so
none of it folds into a constant, as exp's does (its `fh` is in [1, 2)). Rust's
`log` is 11 instructions shorter than the C (64 against 75), so the directed
function ends 11% to 15% above the C's count (83.4 to 86.4 against 75.3), and
log executes 12 to 13 instructions per ns, the rate of a core near its issue
width: each added instruction costs its share, and the ratio of about 1.18
follows the ratio of instructions. sin issues about as many extra instructions
(11 to 14 over the C's 90.8) but runs at 10 to 11 instructions per ns, held by
the length of its dependent chains, so they fit in slots that were idle: its
ratio is 1.0 to 1.08. Earlier experiments in this file (no check of the answer
about 1.11, a constant half gap about 1.15) show that no single part of the
test dominates, and the formulations measured here (the check by xor and
margin, 2 to 6 more instructions) are worse; a floating-point half gap
(`from_bits(bits & EXPONENT) * 2^-53`) would save one instruction in about 85
for upward and downward and was not taken, since it gives up that a zero or
subnormal `fh` is refused.

The decision on 2026-12-17 keeps the 10% goal for both throughput and
latency. Repeat the comparison on a quiet machine with CPU time or retired
instructions for the same verified work. The historical 1.18 throughput
ratio and 0.93 to 0.95 latency ratio motivate that measurement. If the gap
persists, investigate the fast path while preserving the rounding check.
Keep only correctly rounded modes for `exp`.

## The functions with rounding modes in ./bm and perf (2026-12-09)

`benchmarks/math/run.sh` and `examples/perf.rs` no longer hold lists of the
functions that take a rounding mode (they were "exp, log and sin only" in two
places each, edited by every function's chunk): both read the registry
`tests/support/functions.rs`. `run.sh` takes the names from its lines
(`sed`), checks `--rounding upward|downward|towardzero` and `--status`
against them for every function listed in `--functions` (before, only a single
function named exp, log or sin passed) and names the functions that take a mode
in the error. `perf.rs` includes the registry's macro (the same file the oracle
and the tests of the flags include) and builds one match from it: per function
the nearest, the three directed modes, and each mode with status, with the
closure picked by the shape of the line (`One`, `Two`, `TryTwo`, `TryOne`), so a
registered function needs no arm, no list entry and no arity. The timed code is
the same: the digests of all functions and modes and the instructions per call
(exp, log and sin in nearest, directed and with status) are identical to the
hand-written arms'. A function without modes keeps its arm, and with a rounding
other than nearest the program stops naming the functions that take one.

## pow in all four rounding modes (2026-12-09)

`pow_with::<mode>` and `pow_status::<mode>` against the C under `fesetround`,
`./bm --functions pow --rounding nearest,upward,downward,towardzero --status`,
the method of the section on exp above (the C built with `-frounding-math`,
digests of C and Rust required equal per mode, which they were). Machine: the
same shared Threadripper, load average 15 and 53 and 15 at the start of the
three runs, with others' builds going on during them (a fourth run, at load 70
to 105, had spreads of 30% to 90% and is not used).

pow's directed modes are `pow`'s fast path unchanged, in round-to-nearest, with
the rounding test replaced by the one of `round_pair` (in the binade of the
result, the mirrored mode for a negative result, the C's own test where the
shortcut declines) and a scaling by a power of two. The other phases are
integer arithmetic, and only the conversion of their result to a double
depends on the mode. Instructions per call on the benchmark's inputs (`perf
stat`, user mode): 213 in round-to-nearest and 229 in a directed mode (+7.6%),
the same in the three directed modes.

Ratio of Rust (opt-level 3) to the C, median of the three runs' ratios, with the
range of the three ratios (spread of the samples within a run: 0 to 22% for
latency, 2% to 54% for throughput, which is why the 12 core throughput of the C
itself reads 21.4 (upward), 22.7 (nearest), 23.4 (downward) and 23.8 ns (toward
zero), modes that cost it the same):

| | nearest | upward | downward | toward zero |
|---|---|---|---|---|
| 12 cores, latency | 1.010 | 1.006 (1.003 to 1.013) | 1.013 (1.007 to 1.015) | 1.010 (1.002 to 1.028) |
| 12 cores, throughput | 0.993 | 1.033 (1.025 to 1.034) | **1.102** (1.033, 1.102, 1.111) | 1.023 (1.009 to 1.035) |
| 1 core, latency | 1.013 | 1.014 (1.002 to 1.033) | 1.011 (1.000 to 1.014) | 1.003 (0.977 to 1.015) |
| 1 core, throughput | 0.981 | 1.027 (1.016 to 1.099) | 1.033 (1.022 to 1.464) | 1.040 (1.029 to 1.043) |

Round-to-nearest is where it was (the machine code of `pow` and `try_pow` is
identical instruction for instruction to that before, at x86-64-v3). In the
directed modes latency is at the C's (0 to 1.4% over) and throughput is 2% to
4% over in 14 of 16 cases: within the bar. The 12 core throughput downward
reads 1.10 (runs: 1.11, 1.03, 1.10, with spreads of 8% to 24%): at this load
that case cannot be told from 1.03 or from 1.11, and the 7.6% instructions say
the true cost is a few percent. The one-core downward throughput run at 1.464 is a
run with spreads of 33% to 48%. Whether to spend effort on the 16 extra
instructions (the biased interval's additions and the mirrored mode) is the
owner's call; the test reads about 25 instructions where the C's reads 10.

`pow_status::<mode>` of that first version modeled the C's flags (a model of the
first phase's exactness and of its spurious underflow, which cost a second pass
over the arguments); it is superseded by the measurement below.

### After the flags were made IEEE 754's (2026-12-09)

The port now raises IEEE 754's flags where CORE-MATH's C differs (the policy: the
port is right where the C is wrong, and MPFR adjudicates, see
`pow-upstream-report.md`), which removed the model of the C's quirks from
`pow_status`: inexact is raised where a result is not exact, and `is_exact` is
called only to find out whether the round-to-nearest fast path's result might be
exact. `pow_with`'s flag-free paths are the same source (only the code that
runs when flags are recorded changed); the machine code of `pow` and `try_pow` is
identical to before at x86-64-v3, instruction for instruction. The three runs of the benchmark again, same method
(load average 12, 56 and 34 at the start; spreads 0 to 55% within a run, with
other builds going on):

Ratio of Rust (opt-level 3) to the C, median of the three runs' ratios (the three
ratios in brackets):

| | nearest | upward | downward | toward zero |
|---|---|---|---|---|
| 12 cores, latency | 1.009 | 1.013 (1.011, 1.041, 1.013) | 1.013 (1.015, 1.013, 1.006) | 1.024 (1.024, 1.011, 1.038) |
| 12 cores, throughput | 0.963 | 1.031 (1.031, 1.224, 1.031) | 1.054 (1.054, 1.097, 1.032) | 1.055 (1.052, 1.145, 1.055) |
| 1 core, latency | 1.015 | 1.017 (1.045, 1.011, 1.017) | 1.002 (0.986, 1.069, 1.002) | 1.013 (1.036, 1.013, 0.986) |
| 1 core, throughput | 0.977 | 1.032 (1.010, 1.051, 1.032) | 1.027 (1.017, 1.037, 1.027) | 0.942 (0.865, 0.942, 1.053) |

Every median is within the 10% bar (the worst, 1.055, is toward zero on 12 cores
throughput, whose three runs read 1.05, 1.15 and 1.06 at spreads of 6% to 17%).
`pow_status::<mode>` against `pow_with::<mode>` (medians of the three runs):
latency -1% to +13%, throughput +3% to +27% (on one core +25% in
round-to-nearest and +6% to +27% in the directed modes, where it is `is_exact`
and the second pass over `rh`; +3% to +8% in the directed modes on 12 cores).
No bar applies.

Raw samples are kept locally, not in the repository
(`.evidence/pow-modes/bm-1.json` to `bm-3.json` and `bm-5.json` to `bm-7.json`,
and the tables `bm-N.txt`).

## exp2, exp10 and expm1 in all four rounding modes (2026-12-09)

Ported from the pinned C with the structure of `exp`: a fast path in
round-to-nearest whose rounding test is made in the mode (`round_pair` for
exp2 and exp10, whose fast results lie in [1, 2) before scaling;
`round_pair_scaled` for expm1, whose results have any binade and sign), then
the C's own test with `round_sum`, then an accurate path that is staged
(round-to-nearest double-double rounded by the sign of its tail, relative
bound 2^-84) and falls back to the C's arithmetic emulated operation by
operation. The helpers shared by the three C files live in
`src/exp_family.rs` (copies of exp's, `#[inline(always)]`) so that exp's
machine code is untouched: disassembly at x86-64-v3 before and after, all 18
functions of exp's module identical.

Oracle (C under `fesetround`, results and flags, FMA run): exp2 12,441,938
inputs per mode, exp10 12,272,426, expm1 12,291,251, 0 mismatches; tables of
IEEE 754 flags hold the C and the port. The staged paths equal the emulation
on 60 million (argument, mode) pairs each. As a check independent of the
oracle, the C itself equals MPFR (correctly rounded, subnormalized) in all four
modes on 4.5 million random and edge inputs per function: no C deviation found.

Points specific to each function:

- exp2: an integer argument is exact (2^n for -1074 <= n <= 1023, no flag, the
  subnormal ones included); the fast path hands integers to `cr_exp2`. The
  C's `eps` (0x1.fdp-63) is below the 2^-62 `round_pair` requires, so the
  directed test uses 2^-62 and the C's own test follows. No result rounds up
  to exactly 2^-1022 from below.
- exp10: 10^n is exact for n = 0..22. Where `jt` is a multiple of 4096 (|x|
  below 3.7e-5) the C ends with a sum that drops a term, so that branch is
  emulated, never staged.
- expm1: for |x| < 2^-53 the C computes `fma(2^-54, |x|, x)`, a product that can
  fall below the helpers' 2^-969 limit; the result (x, or its neighbor toward
  zero) is decided exactly per mode instead. The largest subnormal rounds
  upward to 2^-1022 yet is tiny after rounding, and the C raises underflow
  there, as IEEE 754 requires (a table row). The saturation toward -1 uses
  `round_sum` and `round_product` on the C's expression.

### Speed (./bm, 3 runs, load 25 to 100, medians of 11 samples; ratio to the C)

exp2 and exp10 meet the 10% bar: latency 0.94 to 1.05 in every mode, one and
12 cores; throughput 0.83 to 0.98 in nearest and 1.04 to 1.12 in the directed
modes (a few single samples at 1.2, with spread above 30%). expm1 does not:
latency 0.98 to 1.04, but throughput 1.02 to 1.13 in nearest and 1.15 to 1.32
in the directed modes. perf stat (instructions per call, benchmark domain):
expm1 75 nearest, 100 upward; exp2 70 and 77. The extra 25 instructions of
expm1 are the directed rounding test (`round_pair_scaled`, as in log, where the
same effect gives 1.18) and its fallback test; the C's own `ub != lb` test is
what the nearest path runs. A cheaper test for the two halves of expm1 (its
|x| < 0.25 result lies in [-0.22, 0.28], any binade) was not found in this
chunk; this is the open question of log's throughput again.

## Accurate exponential paths (2026-12-17)

The accurate paths for `exp`, `exp2`, `exp10` and `expm1` now emulate the
C operations in the requested mode. The former `round_tail` shortcut used
the sign of a tail computed in round-to-nearest. Its justification required
a bound on both double-double evaluations relative to the exact value.
Sampling could not establish that bound on all inputs. The library offers
only the correctly rounded exponential.

The regression tests retain the random samples and the neighborhoods of
the exceptional inputs. They now compare the public directed result with
the emulated accurate path for every selected input. The controls force
each accurate path into round-to-nearest in a directed mode, including both
branches of `expm1`. The C oracle must detect those changes.

Historical timings in the previous sections used a different implementation.
The 10% target still requires measurement on a quiet host with the CPU clock.

## NaN bits (owner, 2026-12-12)

Correct rounding fixes every numeric result's bits; a NaN's sign and payload
it does not. Measured on x86-64 (GCC 16.2.0, CORE-MATH b438e5e4; the port at
the working tree of 2026-12-12; .evidence/nan-survey, not tracked):

| call | C | port |
|---|---|---|
| log(-1), log1p(-2), acos(2) | 0xfff8000000000000 (0.0/0.0: x86's default NaN) | 0x7ff8000000000000 |
| sin(+inf), sinpi(+inf), pow(-1, 0.5) | 0x7ff8000000000000 | 0x7ff8000000000000 |
| log, exp, acos of 0x7ff0000000000123 | 0x7ff8000000000123 (x + x) | the same |
| sin of any NaN | 0x7ff8000000000000 | the same |

The C's 0.0/0.0 gives the chip's default NaN (positive on AArch64). x + x
keeps a payload where the chip propagates it (x86-64, AArch64 by default) and
not elsewhere (RISC-V returns its canonical NaN). Rust fixes the bits of no
NaN produced by arithmetic, nor of the constant f64::NAN; from_bits, to_bits,
abs, copysign and negation keep every bit.

The rule (owner, 2026-12-12; the fixed NaN is ARM's default, the owner's
choice): an invalid operation returns the positive quiet NaN with zero
payload, built with from_bits; a NaN argument returns itself with the quiet
bit set, by integer operations, sign and payload kept (IEEE 754-2019 6.2.3
recommends keeping the payload). The same rule was suggested to CORE-MATH on
2026-12-12.

Two NaN arguments (owner, 2026-12-13): a signaling NaN before a quiet one,
else the first, quieted (`quieted_of_two`): AArch64's order (FPProcessNaNs).
6.2.3 leaves the choice open. Until then the port took the first. Measured
on x86-64 (GCC 16.2.0, b438e5e4, -O2 -ffp-contract=off -frounding-math
-mfma), with q quiet and s signaling:

| call | C | port |
|---|---|---|
| atan2(q1, q2), pow(q1, q2) | q1 | q1 |
| atan2(q1, s2), pow(q1, s2) | q1 | s2 quieted |
| atan2(s2, q1), pow(s2, q1) | s2 quieted | s2 quieted |
| atan2(s1, s2), pow(s1, s2) | s1 quieted | s1 quieted |

The C's pow returns x + x for a NaN x whatever y is, so it keeps x on every
chip; its atan2 returns y0 + x0, whose NaN the chip picks (x86-64: the first
operand; AArch64: a signaling one first).
