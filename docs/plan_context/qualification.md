# Qualification notes

## Give-up inputs (2026-12-08)

The oracle at the pinned revision `4531625f` reports `aborts=26` for atan2 in
both FMA modes, all from `atan2.wc`, with matching digests
(`d830d580dc79ed2d`). They are 25 distinct input pairs: `atan2.wc` lists
`0x1.7fffffffffffdp-51,0x1.ffffffffffffap-1` twice. ExNative reported the
same 25 pairs to core-math@inria.fr on 2026-12-07, against upstream master
`2a0cf1c8`. pow reports `aborts=0`.

Upstream master was still `2a0cf1c8` on 2026-12-08. Between the pin and
master no C file of the 20 ported functions changed: `atan2.c` and `atan2.wc`
are identical. Master adds 344 hard-to-round cases to `pow.wc` (`f57ba128`),
fixes `sin.wc` (`42b1a900`) and adds a comment to `log2.wc`. Moving the pin
therefore changes only the oracle's inputs.

## Typed errors

- The C oracle protocol stays: the C build renames `exit`, and `eval` writes
  `BAILED` for an input on which the C gives up. The port must return an error
  on exactly those inputs.
- The baseline check accepted a port result of NaN on a `BAILED` input,
  because `BAILED` is itself a NaN and the comparison treats all NaNs as
  equal. The typed-error check requires the error explicitly.
- atan2 gives up in `tint_tod` before converting its 192-bit result `a`.
  The best available approximation is the rest of that conversion. A second
  oracle build whose `exit` returns lets the C finish the same conversion, so
  the approximation is checked against the C itself.
- pow gives up at the end of `cr_pow`, where the C has no code after `exit`.
  Its approximation is the port's rounding of the last phase's result, checked
  by a unit test of that tail, because no known input reaches it.

## Performance bar

The owner asked on 2026-12-08 that performance be at least as good as the
original. This plan reads that as at least as fast as CORE-MATH's C in
throughput and latency, on one and on twelve cores, with matching result
digests, and no slower than the imported port. The README's earlier target was
within 10% of C.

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
only rounding mode Rust uses. The other 7 need more precision. The port still
reports all 25, as the C does. Returning the 18 as proven results would depart
from the C, so it waits on upstream's fix or an explicit decision.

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
  now cleared on `|v0|` (`crate::clear_fraction`): a value with no other
  use, which LLVM masks with `vandpd`. A first version used `floor` (one
  `vroundsd`, about four cycles); the mask takes two.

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

cos, sin and log2 latency read 1.00-1.04 with wider spreads. Interleaved,
order-balanced runs confirmed the tanh (2.3%) and cosh (2.6%) gaps before
the `|v0|` mask; their hot paths now have no general-register crossing the C
lacks and no stack traffic, so the rest lies in scheduling or table
handling still to find. acosh computes its reduction with integer table
operations, as the C does.

Separately, on baseline x86-64 without SSE4.1, exp's `round_ties_even` can
lower to a call into the C library. That predates this work and is not
measured here.
