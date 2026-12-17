# log2p1 and log10p1

The port of CORE-MATH's binary64 `log2p1` and `log10p1`, each with the four
rounding modes (`NAME_with::<R>`) and the exception status (`NAME_status::<R>`),
compared bit for bit with the C in each mode and with its flags (about 16
million rows per function and mode: the worst cases of the `.wc` files, the
special values of `tests/oracle/extras/logp1.rs`, and 12 million random ones;
duplicate inputs are not removed and the number of distinct inputs was not
measured). The oracle finds no difference with the C in any mode, nor in the
flags. MPFR (`tests/mpfr/logp1.c`) was run on the arguments where the port first
differed from the C and on the four dead table entries, and the tininess
boundary arguments, and agreed with the port's final results there.

## Structure

Both are `log`'s design: a fast path (`cr_log_fast`, a table of reciprocals and
logarithms, two polynomials) whose result `h + l` and error bound the C tests
with `h + (l - err) == h + (l + err)`, an accurate path of exact `dint64_t`
integer arithmetic for the logarithm of `xh + xl = 1 + x`, and, for
|x| < 2^-5, a polynomial (`Pacc`) with a table of exceptional cases. Each
function has its own copy of `dint` (the C's `dint_log2p1.h` and `dint.h` differ
only in the constants), as the README's "Helpers" asks.

- The fast path's test is `round_pair_scaled` in the directed modes, with the
  C's own test (`c_test` of `src/rounding.rs`, the helper `log1p` and the other
  ports share) where that declines.
- The accurate path's `dint` code takes the mode only in its last sum
  (`dint_tod`).
- The polynomial of the small range (2^-105 <= |x| < 2^-5 for `log2p1`,
  2^-900 <= |x| < 2^-5 for `log10p1`) must be run in the mode, operation by
  operation. With round-to-nearest intermediates and only the last sum in the
  mode, 1 to 2 arguments in 16 million per directed mode were rounded one unit
  away from the C, and MPFR (run on them) gave the C's result (`log2p1`: 0xbea5e6d819854fd2
  downward, 0x3cd4563f61023f70 and 0x3df30bf3d070aef7 upward; `log10p1`:
  0xbc923f6777b3aab6 and 0xbd1c5277d4bc799e downward, 0x3eee38b4b7596fa7
  upward). Why: argued, not shown: the exact result is within about 2^-105 of a double, and the C's
  directed roundings fall on the right side of it. `accurate.rs` has
  `fast_two_sum_in`, `a_mul_in` and `s_mul_in`, the C's `fast_two_sum`, `a_mul`
  and `s_mul` with `round_sum`, `round_product` and `round_fma`. Those helpers
  are exact for every input and check their conditions at run time, so the
  products' size no longer needs arguing.
- The tiny range (|x| < 2^-105 or 2^-900, where the result is `x` times the
  constant `1/log(2)` or `1/log(10)`): the C scales `x` by 2^106, forms
  the product as a double-double with `s_mul`, rounds the sum, and corrects it
  with an `fma` whose product is far below 2^-969 and whose result may be
  subnormal. The branch this port came from decided the range without those
  operations (a normal result as the mode's `round_sum` of the scaled
  double-double, a subnormal one from integers: `x` is `m * 2^-1074`, the
  constant `INVLOGH + INVLOGL` is an integer `C_INT / 2^K`, and `m * C_INT`
  has its integer part and fraction in 192 bits). That was a rounding
  shortcut, tested against the C and not proven, and under the owner's rule it
  is out of the default path: `tiny` now runs the C's operations one by one in
  the mode (`s_mul_in`, `round_sum`, `round_product`, `round_fma`), which
  are exact for every input since `round_product` and `round_fma` handle
  products below 2^-969. The closed form stays in `tiny.rs` for tests
  (`shortcut`): a unit test holds `tiny` equal to it in the four modes on
  subnormal and normal arguments, and in round-to-nearest equal to the C's
  arithmetic as written. The special case of `log2p1` at |x| =
  0x0.2c316a14459d8p-1022 (the C returns `fma(+-2^-600, 2^-600,
  +-0x1.fe0e7458ac1f8p-1025)`) is `round_fma`. The integer position of the
  product remains in the status functions, which decide underflow at the least
  normal result from it (IEEE 754's tininess after rounding), checked against
  MPFR in the tables.

  Proof attempt, 2026-12-13 (the owner's policy asks for a lemma first): the
  claim "the closed form equals the C's sequence of operations, each rounded
  upward, for every subnormal `x` of `log2p1`" as one SMT query (the 64 bits of
  `x` the only unknown; the closed form in bit vectors of 192 bits, the C's
  sequence in the floating-point theory, `fp.fma` included). Restricted to
  magnitudes below 2^16 units of 2^-1074 Bitwuzla answers `unsat` in about 5
  minutes (so the encoding is not trivially wrong, and the closed form and the
  C agree there). For the whole subnormal range Bitwuzla (30 minutes) and
  cvc5 (30 minutes) gave no answer; the other three directed
  modes, the normal arguments and `log10p1` were not tried after that. No lemma
  is added, and the default path runs the C's operations.
  Cost of that choice, measured with user CPU time on a shared machine (8.2
  million calls on arguments of the range, a third of them subnormal, least of
  5 runs; the benchmark's domain does not contain these arguments): the
  directed modes take about 112 ns per call against about 23 ns for the closed
  form (about 5 times; `log2p1` and `log10p1` alike), and round-to-nearest 14.6
  ns against 8.5 ns. What a future opt-in mode would gain: that factor in the
  tiny range, at the price of a rounding shortcut that is tested (the unit test
  holds it to the emulation on about 1.4 million arguments per function in every
  mode, and the oracle holds the emulation to the C) and not proven.

## Exact results and the exception status

- `log2p1(x)` is exact (an integer) where `1 + x` is a power of two: `x = 2^n -
  1` for n from 1 to 53 (the C's table `T`), and `x = 2^-k - 1` for k from 1 to
  53 (`-1 < x <= -1/2`). `log10p1(x)` where `1 + x = 10^n`: n from 1 to 15
  (`T` and `U`). They raise no flag, in any mode, and the controls change each
  table.
- Underflow follows IEEE 754's tininess after rounding to 53 bits with an
  unbounded exponent (the C's convention and the project's). It is not "the
  result is below 2^-1022": for `log2p1` at `0x0.b17217f7d1cf7p-1022` the exact
  result is 2^-1022 minus 0.872 of the least subnormal, so upward returns
  2^-1022 and still raises underflow (the rounding to 53 bits gives 2^-1022 minus
  half a least subnormal), while `0x0.b17217f7d1cf8p-1022` (exact result 2^-1022
  plus 0.571) does not. For `log10p1` at `0x1.26bb1bbb55515p-1021` (exact result
  2^-1022 minus 0.444) round-to-nearest returns 2^-1022 and raises underflow,
  upward returns it and does not (the rounding to 53 bits is 2^-1022). The C
  comments agree with both (`log2p1`: "for all rounding modes we have underflow
  for |x| <= 0x1.62e42fefa39eep-1023", the same number; `log10p1`: its `X0`). The
  status functions decide this from the exact position of the product
  (`tiny_after_rounding`), and the tables in `tests/support` carry rows for the
  two arguments and their neighbors, checked against MPFR.

## What the C does that this port does not reproduce, or finds odd

No result or flag differs from MPFR's anywhere the tests looked. Three notes:

1. `log2p1.c`'s `exceptions` table has four entries (the 101st to the 104th,
   |x| about 2^-106) below 2^-105, where (by reading the C) the accurate path takes its tiny
   branch before it looks at the table, so they are not read. Shown: the port's results for the four arguments
   in the four modes equal MPFR's.
2. `cr_log2p1_accurate` takes `x = 2^e` for an exact case with
   `e = (t.u >> 52) - 0x3ff` where `t.u` includes the sign bit, so for a
   negative power of two it would return `e + 2^-48` with `e` at least 1025
   (by reading the C; not run). `-2^-k` reaches that line only if the fast path
   fails for it; a unit test shows it does not for -0.25 to -2^-5 in any mode,
   and -0.5 is exact before the accurate path. The code is translated as written.
3. `cr_log10p1_accurate`'s table of 13 hard cases repeats the twelve exact
   arguments `10^n - 1` that the caller has already returned, and has one real
   case, `0x1.d01b2ef68a124p+763`, whose result is a sum of two doubles
   (rounded in the mode).

## Speed

Measured with `perf stat` (user cycles and instructions per call, one core,
the least of 7 runs, the benchmark's inputs, the C built with `-O3
-march=x86-64-v3 -ffp-contract=off` and `-frounding-math` for the directed
modes, the Rust with fat LTO and one codegen unit). The machine was shared
(load average 25 to 120), so `./bm` wall-clock ratios in three runs spread by
tens of percent (for example `log10p1`, 12 cores, upward throughput: 1.09,
1.36); the cycle counts are the steadier measure. Rust cycles over C cycles:

| | nearest | upward | downward | toward zero |
| --- | --- | --- | --- | --- |
| log2p1 throughput | 0.81 | 1.05 | 1.02 | 1.11 |
| log2p1 latency | 0.91 | 0.91 | 0.92 | 0.91 |
| log10p1 throughput | 0.95 | 0.99 | 1.06 | 1.06 |
| log10p1 latency | 1.01 | 1.00 | 1.00 | 1.00 |

Instructions per call: C 114.2 to 115.3 in every mode; Rust 117.7 (`log2p1`)
and 113.0 (`log10p1`) in nearest, 134.6 to 137.7 and 129.3 to 132.4 in the
directed modes, the +16 to +20 being `round_pair_scaled`.

What was found on the way, measured:

- `log10p1` upward ran at 21.7 ns per call against 11.1 ns for nearest
  (`perf stat`: 83 cycles against 44 per call, with 15 percent more
  instructions), and 12.1 ns after `e as f64` in `cr_log_fast` became
  `b(0x4330000000000000 | (e + 1075)) - b(0x4330000000000433)` (the same
  value). Replacing the directed test with the plain one also gave 11.1 ns.
  The cause is argued, not shown: the conversion instruction merges into a
  register it does not write.
- `log2p1` had 0.47 branch mispredictions per call (9.5 million in 20 million
  calls) against 0.06 for `log10p1`; testing `v >> 52 == 0xbfe` in place of
  `e == -1 && x < 0.0` brought it to 0.06 and nearest from 56 to 44 cycles per call.

Tried and not done: nothing cheaper than `round_pair_scaled` was added (the
owner's rule: a new rounding shortcut needs a machine-checked proof). Where the
remaining directed cost goes: the extra 16 to 20 instructions per call of
`round_pair_scaled` (half gap from the exponent bits, two more sums, the
check of the answer), which `log` pays too. Not tried: splitting the two
branches of the fast path so that the constant error bound of the large
branch folds into the test.
