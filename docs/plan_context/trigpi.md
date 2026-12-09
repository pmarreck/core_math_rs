# sinpi, cospi and tanpi

The port of CORE-MATH's binary64 `sinpi`, `cospi` and `tanpi`, each with the
four rounding modes (`NAME_with::<R>`) and the exception status
(`NAME_status::<R>`), compared bit for bit with the C in each mode and with
its flags (12.8 million inputs per function and mode: the worst cases of the
`.wc` file, the special values, the multiples of small fractions
`tests/oracle/extras/trigpi.rs` and random ones).

## How the modes work here

- The C's fast paths end with `lb == ub` for `lb = (r - er) + sh` and `ub =
  (r + er) + sh`. `decide` (`src/sinpi/mod.rs`) is that test in
  round-to-nearest, and in a directed mode `scaled_test`, the test of `round_pair_scaled` (the
  same two sums with the interval moved half a gap), then an exact split of the
  sum by TwoSum when that declines. The fast paths' arithmetic stays in
  round-to-nearest.
- The accurate paths (`as_sinpi_zero`, `as_sinpi_refine`, `as_cospi_zero`,
  `as_cospi_refine`, the second half of the moderate branch of `cr_tanpi`,
  and `as_tanpi_database`) end in `res = th + tl` or the like, with no exact
  case analysis, so the C's result in a directed mode is the rounding of the
  double-double that its own directed arithmetic produced. For almost all
  inputs that equals the correctly rounded result whatever the intermediate
  roundings, but a worst case of `cospi` (x = 0x1.53d1101816a31p-10 and
  0x1.69c0e1dfbf177p-3, in the downward and toward-zero modes) has a result
  2^-54.6 ulp below a double, which the approximation `tsh + tsl` in
  round-to-nearest places on the double (`tsl` is exactly 0) and the C's
  directed intermediate sums place just below it. MPFR agrees with the C
  there (`tests/mpfr/trigpi.c`: 0x3fefffee9c117c1f and 0x3feb32b7ac93ddee),
  so the port emulates each `+`, `-`, `*`, `fma` and division of those paths
  in the mode (`add`, `sub`, `mul`, `fm` in `src/sinpi/mod.rs` and `div` in
  `src/tanpi/mod.rs`, plain operations in round-to-nearest): that is what
  makes the port equal to the C there, and correct.
- The emulation costs about 1 microsecond per call of an accurate path, and
  those paths run for 2.3% of the arguments of sinpi and cospi (the C's own
  test, `lb == ub` with its `eps`, fails that often), which put the directed
  modes 2 to 3 times over the C's time. So the accurate path runs first in
  round-to-nearest, and the emulation only where that does not settle the
  result (`settled`, `src/sinpi/refine.rs`): the pair `th + tl` is more than
  2^-80 (relative) from a double, and the mantissa of `tl` is not near all
  zeros or all ones (where the C goes to its table of exceptions). The pair
  in the mode differs from the one in round-to-nearest by a relative 2^-101 to
  2^-102 at most (a unit test, over 200,000 random remainders and indices per
  function), so the directed rounding of either is the same, and the result
  is the C's. The emulation runs for well under 1 argument in 10^8 (the worst
  cases among them).
- The ranges where the C scales a tiny argument (sinpi below 2^-960, tanpi
  below 2^-916) have products below the 2^-969 the helpers handle. The result
  there is the subnormal rounding of a double-double: `round_to_grid` takes the
  floor or the ceiling of `a + bb` for `a < 2^53` and `|bb| < 1` by exact
  comparisons, in units of 2^-1074.

## Results that are exact (no inexact flag)

- `sinpi(n)` is a zero with the sign of `x`, `sinpi(n + 1/2)` is +-1.
- `cospi(n)` is +-1, `cospi(n + 1/2)` is +0, `cospi(+-0)` is 1.
- `tanpi(n)` is a zero (the C gives -0 for an odd positive integer and +0 for an even
  one, and the signs for negative `x` follow from tanpi being odd; checked bit for bit),
  `tanpi(n + 1/2)` is an infinity with division by zero, `tanpi(n + 1/4)` and
  `tanpi(n + 3/4)` are +1 and -1.
- Every double of magnitude 2^52 and up is an integer, so those results are
  exact too.

## C deviations found

None. The C agrees with IEEE 754 on every row of the tables of flags
(`tests/support/{sinpi,cospi,tanpi}_status.txt`, written by hand from the
standard), and with MPFR on the two cases above.

## A flaky check found on the way

`./test` failed once with "the atan2 give-up test did not run": `verify_atan2`
grepped the log for a line starting with `atan2 give-up: `, but libtest, with
several threads and `--nocapture`, writes `test NAME ... ` in pieces on its own
thread, and a unit test's `println` can land inside it (`test exp::... ...
atan2 give-up: 50 pairs ...` then `ok` on the next line). Reproduced as 3
failures in 360 runs of the unit tests (6 parallel loops, a loaded machine),
independent of the port; the lines are whole, so the check now takes each from
its first word to the end of the line, with a control on a synthetic
interleaved line (`tests/core-math/functions/atan2.sh`). The `oracle-compare`
lines of the integration tests are printed by tests that run for seconds and
are still matched at the start of a line: the same race is possible there, at a
much lower rate.

Superseded: the check no longer runs the tests with `--nocapture`, so no line
depends on the interleaving (see "How the check reads test output" in
`full-port.md`); the atan2 workaround is gone.

## Underflow

`sinpi` and `tanpi` of the subnormal integer 1433540284805664 (bits
0x000517cc1b727220) and below are tiny in every mode (the result is 2^-1022
minus 2.08 least subnormals), the next integer's is 2^-1022 plus 1.06 of
them: no result rounds to exactly 2^-1022 from below.

## Speed

Ratios of the Rust to the C's time per call (`./bm`, opt-level 3, x86-64-v3, the
C under `-frounding-math` for the directed modes), two runs of the final code
under the shared lock, on a machine that others were loading (load average 27
to 190; the spread of a case is often 2 to 10% and up to 50%). Throughput and
latency, one core and 12 cores; each cell is the least and the greatest of the
two runs. The raw samples and digests are in the bm JSON of the runs (kept
outside the repository).

| function | mode | 1 core latency | 1 core throughput | 12 cores latency | 12 cores throughput |
| --- | --- | --- | --- | --- | --- |
| sinpi | nearest | 0.77-0.78 | 0.96-1.10 | 0.77-0.78 | 1.01-1.05 |
| sinpi | upward | 0.79-0.81 | 0.65-0.76 | 0.82-0.82 | 0.80-0.82 |
| sinpi | downward | 0.81-0.82 | 0.76-1.15 | 0.82-0.83 | 0.78-0.87 |
| sinpi | towardzero | 0.82-0.84 | 0.77-0.79 | 0.83-0.83 | 0.84-0.88 |
| cospi | nearest | 0.85-0.91 | 0.84-0.85 | 0.86-0.87 | 0.80-0.82 |
| cospi | upward | 0.90-0.91 | 0.96-0.96 | 0.89-0.89 | 0.95-1.03 |
| cospi | downward | 0.89-0.91 | 0.96-0.98 | 0.88-0.91 | 0.93-0.98 |
| cospi | towardzero | 0.91-0.92 | 0.99-1.00 | 0.89-0.92 | 0.96-1.06 |
| tanpi | nearest | 1.03-1.03 | 1.05-1.32 | 1.04-1.04 | 1.03-1.08 |
| tanpi | upward | 0.99-0.99 | 1.04-1.08 | 1.00-1.01 | 1.07-1.08 |
| tanpi | downward | 1.00-1.01 | 1.07-1.09 | 1.00-1.00 | 1.10-1.14 |
| tanpi | towardzero | 1.01-1.02 | 1.07-1.09 | 1.01-1.04 | 1.11-1.15 |

sinpi and cospi are within the bar of 10% in every case but two noisy samples
of sinpi (1 core throughput, 1.10 and 1.15 in the run whose C spread was 40%).
tanpi meets it at latency and, in round-to-nearest, at throughput (1.03 to 1.08;
one sample of 1.32 had a spread of 30% in the C), and is up to 15% over it at throughput in the
directed modes: 1.04 to 1.09 on one core, 1.07 to 1.15 on 12 (downward and toward zero
1.10 to 1.15), so the bar is missed there by up to 5%. Where the cycles go for tanpi in a
directed mode: the fast path is the C's operations (a division, a double-double product and
sum), plus the rounding test of `scaled_test`, about ten more instructions than the C's two
sums and a comparison (the half gap from the exponent bits, two fused multiply-adds for the
ends of the interval, the check that the result keeps the binade of `th`); before the two
fused multiply-adds replaced a product and three sums the directed throughput was 1.14 to
1.21. Only 174 arguments in a million need the exact split and 139 the accurate path. A
further saving would need a cheaper form of the test than the exponent arithmetic.
