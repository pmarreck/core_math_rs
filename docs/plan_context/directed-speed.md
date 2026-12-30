# Directed-mode speed: the functions over the 10% bar

## CPU selection on December 30, 2026

The first binary32 and binary64 measurements of CORE-MATH `441f0ee7`
failed the CPU affinity check. Linux `taskset` can print a list of
noncontiguous CPUs as a range with a stride. For example, `25-33:4`
selects 25, 29 and 33. The previous runner also selected the intervening
CPUs. Pinning a worker to one of those CPUs can succeed even when its
parent was restricted to the original list.

Commit `0b42897` fixes both runners. With the original masks, both
selected exactly the twelve requested CPUs and reproduced the result
digests in short runs. Discard the earlier timings for qualification.
The binary64 comparison still needs a fresh run. The [sinpi and cospi
comparison](rattle.md) used a single CPU directly and was independent
of this selection code.

### Binary32 repeat with verified CPU selection

All three functions met the 10% target in round-to-nearest. All three
exceeded it in upward, downward and toward-zero rounding. Each cell
gives the range of Rust/C ratios for median thread CPU time per call
across one and twelve workers. The nearest column combines both tests.
Latency measures dependent calls and throughput measures independent
calls. A ratio above one means Rust used more CPU time.

| Function | Rust opt-level | Nearest | Directed latency | Directed throughput |
| --- | --- | --- | --- | --- |
| sinf | 3 | 1.006–1.016 | 6.650–8.432 | 16.268–22.863 |
| sinf | s | 1.006–1.017 | 6.802–8.329 | 16.441–22.469 |
| expf | 3 | 1.009–1.015 | 6.021–7.799 | 17.446–23.477 |
| expf | s | 1.004–1.024 | 6.040–7.832 | 17.664–23.667 |
| logf | 3 | 1.001–1.012 | 5.318–6.746 | 15.212–19.479 |
| logf | s | 0.997–1.014 | 5.354–6.752 | 15.277–19.437 |

We measured the library at `0ced924` with the affinity fix from
`0b42897` on an AMD Ryzen Threadripper 3990X targeting x86-64-v3.
The C reference used `-O3`, with `-frounding-math` for directed modes.

```sh
./bm32 --functions sinf,expf,logf --rounding nearest,upward,downward,towardzero \
  --count 100000 --repeat 20 --samples 11 --jobs 12 --json results.json
```

The host was 94.8% idle before the run and 89.9% idle with the benchmark
included. Each selected core's sibling stayed at least 95.9% idle on
average. The reported CPUs matched the requested set. All 156 cases
passed the digest and sample checks. For twelve workers we averaged
their CPU times within each sample before taking the median.

The largest sample spread (range divided by median) was 12.3% for C
and 6.1% for Rust. Even the largest Rust sample divided by the smallest
C sample stayed below 1.10 for every nearest comparison. The smallest
Rust sample divided by the largest C sample exceeded 1.10 in every
directed comparison.

## Log `round_pair_scaled_fast` and quiet remeasurement, 2026-12-22

Replaced `log`'s main fast-path `round_pair_scaled` call with
`round_pair_scaled_fast` (`src/rounding/scaled_fast.rs`), marked `log_with`
and its mode wrappers `#[inline(always)]` and `directed::tiny` `#[cold]`, and
simplified the special/tiny range checks in `src/log/directed.rs` (leaving
plain round-to-nearest `log` machine code byte-for-byte identical).
`round_pair_scaled_fast` checks fixed bounds (`1010 <= fh_exp < 1042`,
`|fl| < 0x1.fp-19`, `eps >= 2^-69`) instead of computing `|fl| + half_gap`,
extracting its exponent, and multiplying by `ULPS`; SMT lemmas
(`round_pair_scaled_fast_guard` and `round_pair_scaled_fast_{upward,downward,towardzero}`)
chain directly to `round_pair_scaled` in Bitwuzla and cvc5, with `tools/ir`
coverage across 356 binary64 vectors per mode.

Measured before (`3c5e390`) and after on AMD Ryzen Threadripper 3990X with
`./bm --functions log --rounding nearest,upward,downward,towardzero --samples 11 --count 100000 --repeat 50`
(median per-call thread CPU ns, `Rust_fast / C_rm`, spreads 0–5% in directed modes;
raw JSON in `.evidence/dec22-log/{baseline,final}.json`):

| Mode | Throughput, 1 core (before -> after) | Throughput, 12 cores (before -> after) | Latency, 1 core (before -> after) | Latency, 12 cores (before -> after) |
| --- | --- | --- | --- | --- |
| Nearest | 0.96 -> 0.96 (5.48 -> 5.41 ns) | 0.97 -> 0.95 (5.73 -> 5.66 ns) | 0.93 -> 0.93 | 0.93 -> 0.93 |
| Upward | 1.47 -> 1.45 (8.41 -> 8.12 ns) | 1.46 -> 1.47 (8.42 -> 8.34 ns) | 0.95 -> 0.92 | 0.95 -> 0.92 |
| Downward | 1.56 -> 1.39 (8.93 -> 7.88 ns) | 1.56 -> 1.38 (8.97 -> 7.92 ns) | 0.96 -> 0.91 | 0.97 -> 0.90 |
| Toward zero | 1.55 -> 1.45 (8.85 -> 8.16 ns) | 1.48 -> 1.44 (8.77 -> 8.18 ns) | 0.96 -> 0.92 | 0.97 -> 0.92 |

All four rounding-mode digests matched C (`2e485c3baf5a1caf`,
`36d2e9409ce165cb`, `d1e41572ba4a89ef`, `e4627ba84667f71f`). Directed latency
improved to 0.90–0.92x C (8–10% faster than C), and directed throughput dropped
by 0.29–1.05 ns/call (`7.88–8.34 ns` vs C's `5.61–5.74 ns`), still above the
`1.10x` bar. Also tested and rejected: Fast2Sum directed test (higher retired
instructions and +8–10 cycle latency), branchy `m >= sqrt(2)` split in
`fast_approximate` (50/50 branch misprediction regressed throughput to 11.6 ns),
and `mid = fl + shift` before `+- widened` (worse latency and broke the fast
SMT bridge). Because even unchecked `round_pair_scaled` measured 1.18–1.20x C
(`6.85 ns` vs `5.72 ns`), closing the remaining gap to `<= 1.10x` on a 5.6 ns
function without relaxing directed-rounding guarantees or using AVX-512 static
rounding remains open (`PLAN.md` `01a282737bc17d679795515d4b545bc4`).

## Log remeasurement with thread CPU time, 2026-12-17

After the overnight checks finished, two runs on disjoint sets of physical
cores confirmed a throughput gap in all three directed modes. Latency and
round-to-nearest met the target in both runs. The table shows median Rust
CPU nanoseconds per call divided by the corresponding C median. The target
is at most 1.10 in every case.

| Mode | Throughput, one core | Throughput, twelve cores | Latency, one core | Latency, twelve cores |
| --- | --- | --- | --- | --- |
| Nearest | 0.950 / 0.961 | 0.960 / 0.891 | 0.927 / 0.934 | 0.940 / 0.934 |
| Upward | 1.478 / 1.473 | 1.476 / 1.402 | 0.948 / 0.953 | 0.951 / 0.961 |
| Downward | 1.556 / 1.220 | 1.532 / 1.511 | 0.962 / 0.997 | 0.963 / 0.963 |
| Toward zero | 1.550 / 1.549 | 1.547 / 1.516 | 0.962 / 0.961 | 0.963 / 0.963 |

The two numbers in each cell are the first and second runs. Both used
`./bm --functions log --rounding nearest,upward,downward,towardzero` with
100,000 fixed-seed inputs, 11 samples and respectively 20 and 100 passes
per sample. Each twelve-core sample averages the twelve workers. Digests
agreed across all implementations and workers in each rounding mode. The
benchmark at cc9b77c used x86-64-v3, Rust opt-level 3, and C at -O3 with
-frounding-math for directed modes. The working tree also included the
revised exponential paths. The log sources were unchanged.

The 64-core machine was lightly loaded but shared. The second run used
cores selected for low background activity during the first. Some
throughput samples still varied considerably. In particular, the second
one-core downward run measured 9.96 ns for C and 12.15 ns for Rust,
compared with 5.65 and 8.80 ns in the first. Keep both observations.
The consistent finding is the missed target. The exact size of the gap
needs a quieter measurement before judging small optimizations.

An experiment specialized the margin check for the non-tiny path's
constant `ERR`. For all binary64 bit patterns of `s`, Bitwuzla and cvc5
found the existing test equivalent to `abs(s) < 2^-18`. Both found a
counterexample when the comparison included equality. With the same inputs
and core set as the first run, this version took 1.41 to 1.54 times C's
CPU time per call for directed throughput. The digests matched. The
specialization did not meet the target and was left out.

## Earlier measurements

The bar (INTENT.md): every function at most 10% slower than the C, in every
mode. Round-to-nearest meets it for every function ported so far. These
directed-mode cases do not, as measured at the commits that brought them in
(ratio of the Rust to the C's time per call, `./bm` under the shared lock,
opt-level 3, x86-64-v3, the C built with `-frounding-math`):

| Function | Directed throughput | Directed latency | Measured at | Details |
| --- | --- | --- | --- | --- |
| log | 1.18-1.20 | 0.94 | 92c6c64 | qualification.md, "log in the directed rounding modes" (owner question open) |
| expm1 | 1.15-1.32 | 0.98-1.04 | 5f683df | qualification.md, "exp2, exp10 and expm1" |
| log1p | 1.12-1.17 | 1.02-1.14 | d5b71e0 | below |
| cbrt | 1.09-1.21 | 1.16-1.24 | d5b71e0 | below |
| rsqrt | 1.02-1.24 | 1.24-1.39 | d5b71e0 | below |
| tanpi | 1.04-1.15 | 0.99-1.04 | 6e6e2b6 | trigpi.md, "Speed" |

The machine was shared during most of these runs (load average 25 to 190,
spreads of a case up to 30-50%), so each number needs a repeat on a quiet
machine before work on it starts. The numbers above the bar recurred across
runs, though, and perf stat counts agree with them (instructions per call, not
time).

## Two causes

**The rounding test of a fast path (log, expm1, log1p, tanpi).** In
round-to-nearest the port runs the C's own test (two sums and a comparison). In
a directed mode it runs `round_pair_scaled` (or tanpi's `scaled_test`): the half
gap from the exponent bits, two fused multiply-adds for the ends of the
interval, the check that the result keeps its binade. That is 14 to 25 more
instructions per call. Where the function already runs near the core's limit of
instructions per cycle (log at 12-13 per ns), they show at full cost in
throughput; where dependent chains leave idle slots (sin, sinpi, cospi), they
hide. Tried and no cheaper for log: a floating-point half gap, a margin check on
fh, sin's form (qualification.md, "Closing the throughput gap of log" and
"One scaled rounding test for log and sin").

**The mode's rounding of one final operation (cbrt, rsqrt).** The C reads the
hardware mode and gets the rounding of its last subtraction (`y - dy` in cbrt,
`r - dr` in rsqrt) from the hardware for free. The port computes that
subtraction's error (Fast2Sum, three dependent additions), compares it with
zero, and steps the bits to the neighbor (a move to an integer register and
back): about 18 cycles on a critical path of about 45 (cbrt) or 40 (rsqrt), so
latency is 1.15 to 1.4 times the C's. Throughput hides most of it. The first
version, with branches on the sign of the error, was 2.3 to 3.8 times the C's
throughput; the branchless `round_sum_ordered` (src/rounding/ordered.rs) fixed
that. (Both were later replaced: see the two sections that follow.)

## Ideas

- cbrt and rsqrt: the biased sum, `RN(a + b + half gap)` in the right
  direction, which removes the error computation. Done (see the last section):
  with the bias just under half the gap, a sum on the grid stays itself, and
  the few sums it can get wrong are the ones the C's own tests already send on.
- The fast-path test: a single form shared by every function whose result lies
  in a known binade (the exp family uses `round_pair` on [1, 2) and meets the
  bar), by scaling the result into [1, 2) where the C's arithmetic allows it.
- Whatever cannot be closed: record the measured cost and, where it is a
  significant trade-off against correct rounding, it becomes a mode the
  library's users choose (INTENT.md, owner 2026-12-08), as asked of exp.

## cbrt and rsqrt: the biased sum (2026-12-09)

The final subtraction of each (`y - dy`, `r - dr`) is `round_sum_biased`
(src/rounding/biased_sum.rs, ordered.rs until 2026-12-10) on a fast path: `a + (b + bias)` in round-to-nearest,
with `bias` just under half the gap between doubles toward the mode. The bias
is a constant for cbrt (|y| in [1, 2)) and comes from r's exponent bits for
rsqrt, off the critical path either way, so the mode costs one addition where
the C's hardware rounding costs none.

The first design rested on a hand argument: the biased sum is the mode's
except for a sum within 2^-53 (|b| + the gap) of a double, and the C's own test
after the sum sends every such argument on. Under the owner's rule of
2026-12-09 (prove, do not argue) the argument was checked by SMT
(docs/plan_context/proofs.md), and it was incomplete: Bitwuzla found that
rsqrt's `de > 100` misses a tiny dr when r is below about 2^-922 (exponent
fields compared, a subnormal's is 0). rsqrt's r never lies there, but the
argument had not said so. The design that was committed instead takes the fast
path only where a lemma's conditions hold, checked at run time, and the exact
`round_sum_ordered` everywhere else:

- rsqrt (`fast_sum` in src/rsqrt/mod.rs): r's fraction at least 8 places from
  either end of its binade; 2^-513 <= r < 2^538; 50 < de (|dr| below 4 units of
  r's last place); and the C's test not firing. Lemma: then the biased sum is
  r - dr rounded in the mode, for every pair of doubles.
- cbrt (`fast_sum` and `first_test` in src/cbrt/mod.rs): 1 + 2^-20 < |y| <
  2 - 2^-20 and |dy| < 2^-24. Lemma: then, where the C's test on the biased
  sum's residual does not fire, the biased sum is y - dy rounded in the mode.
  Where it fires, the sum and the test are redone exactly, so the second
  iteration starts as the C's does.

Each condition is needed: dropping any one of them makes the solvers find a
counterexample (the controls of tests/proofs/controls.nix). Bitwuzla and cvc5
both prove the six lemmas (three modes each): rsqrt in 1.4 to 4.4 s, cbrt in 23
to 185 s per lemma and solver.

Speed of the first design (before the run-time conditions), `./bm --functions cbrt,rsqrt --rounding upward,downward,towardzero`
under the shared lock, before (at load 16 to 74) and after (load
46 to 94), ratio to the C under `fesetround`:

| Function | Latency before | Latency after | Throughput after |
| --- | --- | --- | --- |
| cbrt | 1.16-1.27 | 1.01-1.08 | 0.82-1.29 (spreads 12-74%) |
| rsqrt | 1.23-1.41 | 1.00-1.07 | 0.86-1.35 (spreads 5-107%) |

Latency, which the C's hardware rounding made the hard case, now meets the
bar in every mode, on one core and on 12. Throughput at this load is too noisy
to decide (single samples from 0.82 to 1.35 with spreads up to 107%); it needs
a run on a quieter machine.

## cbrt and rsqrt: round_sum in place of round_sum_ordered (2026-12-10)

`round_sum_ordered`, the branchless sum written for throughput, assumed
`|a| >= |b|` and a normal sum, checked by debug assertions only (left out of
the release builds the tests use). cbrt and rsqrt now call `round_sum`, proven
for every pair of doubles, outside the biased sum's fast path, and
`round_sum_ordered` is gone. `.evidence/bench-before-after.sh` with
`--functions cbrt,rsqrt --rounding upward,downward,towardzero`, HEAD (7363396)
against the change, at load 7 with spreads of 0 to 9%: after/before 0.98 to
1.02 in every case, geometric mean 1.001 for the Rust and 1.000 for the C (the
C's own ratio is the noise floor), so no measurable cost.

The same run, after the change, as ratios to the C under `fesetround` (the
fast and the default Rust agree within the spreads):

| Function | Latency (1 core, 12) | Throughput (1 core, 12) |
| --- | --- | --- |
| cbrt | 1.04-1.05 | 1.02-1.06 |
| rsqrt | 1.04-1.06 | 1.21-1.25 |

The first quiet measurement of the guarded design: cbrt's directed modes meet
the 10% bar; rsqrt's latency does, its throughput does not. HEAD gave the same
throughput for rsqrt (1.21-1.26), so the miss predates this change.

## The checked rounding tests measured (night of 2026-12-11)

The benchmark of HEAD (7e0ff39) against the working tree (round_pair and
round_pair_scaled with their conditions checked at run time, and the C's test
as `c_test`), on a quiet machine, the C's own ratio 0.98 to 1.05
(.evidence/bench/night-2026-12-11, not tracked). Round to nearest is
unchanged. In the directed modes, throughput, Rust over the C, HEAD then the
tree: expm1 1.17 then 2.6 to 2.8; log 1.3 then 1.6; log1p 1.13 then 1.6; sin
1.03 then 1.47; exp 1.09 then 1.24; exp2 and exp10 about 1.05 then 1.18; pow
0.9 then 1.1. Geometric mean over the 157 cases: 0.997 then 1.116.

Two causes, counted on a million inputs of each benchmark domain (toward
zero):

- round_pair_scaled's check (eps at least 12 units in the last place of
  |fl| + the half gap) declines 43% of expm1's calls, 15% of sin's and 12%
  of log1p's (log's: 0.05%), and each decline runs the C's test. Measured in
  those units, eps is at least 4 in all but 0.01% of the calls of sin, log,
  log1p and expm1 on these domains (expm1 over [-40, 709]: 1% below 4). The
  12 comes from the margin: the test widens eps by a quarter, and that
  quarter must cover the C's rounding of fl +- eps (up to one unit) and the
  test's own inner sum (half a unit). Widened to 2 eps (computed exactly as
  eps + eps), a margin of eps covers them once eps is about 2 units; a
  wider interval adds test declines in proportion (about 0.4% to 0.6% now),
  far fewer than the check's.
- The code grew on the common path. exp's toward-zero function went from 171
  to 253 instructions: `c_test` (four round_sums) is inlined at every
  fallback site, though 0.4% of calls reach it. log's went from 116 to 129:
  the check itself (round_pair's check in exp declines no call).

Next: `c_test` out of line (#[cold], #[inline(never)], as expm1 already
wraps it); round_pair_scaled with eps widened to 2 eps and the check at 4
units, if the solvers prove it (a 10-minute counterexample search first,
the proof overnight); then a cheaper form of the check for log.

### The variant at 2 eps and 4 units (2026-12-12, daytime checks)

A copy of the working tree with round_pair_scaled's widening at 2 eps
(`eps + eps`) and its check at 4 units (.evidence/variant-k4, not tracked):

- Declines, on the same million inputs: expm1 0.71% (was 43.8%), sin 1.34%
  (15.2%), log1p 0.67% (12.3%), log 0.04% (0.08%), nearly all now the test's
  own and none the check's.
- The oracle's comparison with the C in the three directed modes of expm1,
  log, log1p and sin: no mismatch in any of the twelve (about 171 million
  results).
- Its lemmas (round_pair_scaled's and sinpi's scaled_test's): Bitwuzla found
  no counterexample in 10 minutes, but neither did it at 1 and 2 units, so
  that says nothing; with the widening dropped (eps alone) both are sat in 0
  and 2 seconds, which makes that a control. The proofs run tonight, in both
  solvers, with the benchmark of the variant against the tree.

### The variant made code (2026-12-13)

round_pair_scaled and sinpi's scaled_test now widen the interval to 2 eps
(`eps + eps`, exact; `fma(+-eps, 2, shift)` in scaled_test) and check eps at
4 units in the last place of `|fl|` + the half gap (`ULPS` = 4 2^-52). The
proofs (tests/proofs/round_pair_scaled_MODE.smt2 and scaled_test_MODE.smt2,
in four pieces by the signs of fh and fl) run overnight; see proofs.md,
"round_pair_scaled and scaled_test at 2 eps and 4 units".

Declines on a million inputs of each function's benchmark domain (the
perf program's generator and seed), per call of the helper, before (the
12-unit check, a quarter of eps wider) and after, the same in the three
directed modes (the results' digests are equal before and after in every
case). Check is the share declined by the condition on eps or fh, test the
share declined by the two sums (they then run the C's test, or for sinpi,
cospi and tanpi, decide_exact):

| Function | Before: check + test | After: check + test |
| --- | --- | --- |
| expm1 | 43.34% + 0.38% | 0.00% + 0.70% |
| log | 0.05% + 0.03% | 0.00% + 0.04% |
| log1p | 11.93% + 0.30% | 0.00% + 0.64% |
| sin | 14.65% + 0.63% | 0.01% + 1.34% |
| cos | 14.53% + 0.60% | 0.01% + 1.33% |
| sinpi | 56.35% + 0.48% | 0.05% + 4.25% |
| cospi | 56.39% + 0.48% | 0.05% + 4.51% |
| tanpi | 0.01% + 0.02% | 0.00% + 0.03% |

(Toward zero; upward and downward differ in the second decimal.) The
sinpi family's test declines grow ninefold (its eps is large against the gap,
so a wider interval touches more sums) and still total 4.3% to 4.6%, from
57%; each decline there takes decide_exact, which is exact and cheap. The
timing of the change is not measured: it needs the benchmark on a quiet
machine (expm1, log1p, sin, cos, sinpi, cospi, tanpi and log, the three
directed modes, throughput and latency).

The widening to 2 eps hid two narrowed error bounds from their controls
(tests/core-math/functions): log1p-scaled-error-narrow narrowed eps to 0.3 of
itself and log-tiny-error-bound-narrow to 0.1; the test then took 0.6 and 0.2
of the bound and the oracle found no wrong result. They now narrow to 0.15
(4598 results differ from the C; 505 before the change, at 0.3) and 0.02 (7;
1 before, at 0.1).
