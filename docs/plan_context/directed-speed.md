# Directed-mode speed: the functions over the 10% bar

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
that.

## Ideas not yet tried

- cbrt and rsqrt: the biased sum, `RN(a + b + half gap)` in the right
  direction, which removes the error computation; it is wrong when the exact
  sum lies on the grid (exact cases such as perfect cubes and powers of 4,
  where the error is zero), which then need their own test. Or keep the step
  to the neighbor in the floating-point domain (a fused multiply-add with the
  half ulp) instead of the round trip through an integer register.
- The fast-path test: a single form shared by every function whose result lies
  in a known binade (the exp family uses `round_pair` on [1, 2) and meets the
  bar), by scaling the result into [1, 2) where the C's arithmetic allows it.
- Whatever cannot be closed: record the measured cost and, where it is a
  significant trade-off against correct rounding, it becomes a mode the
  library's users choose (INTENT.md, owner 2026-12-08), as asked of exp.
