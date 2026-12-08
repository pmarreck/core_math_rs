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
