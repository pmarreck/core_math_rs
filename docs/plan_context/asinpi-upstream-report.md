# asinpi: where CORE-MATH's C is wrong

The pinned C (`src/binary64/asinpi/asinpi.c`) returns a result that is not
the correctly rounded one for six arguments in some rounding mode. The port
returns the correctly rounded result, which MPFR confirms in every case
(`tests/mpfr/invpi.c`, `tests/oracle/adjudicate.rs`); the counts are in
`tests/oracle/deviations.txt`.

All six come from the "generic exceptional case" of `asinpi_tiny` (lines
338-347), which handles the arguments `x = +-0x1.59af9a1194efe * 2^e` whose
result `x/pi` is just below the middle of two doubles:

    if ((au << 12) == 0x59af9a1194efe000llu)
    {
      int e = (t.u >> 52) & 0x7ff;
      h = 0x1.b824198b94a89p-56;
      l = 0x1.fffffffffffffp-110;
      t.f = (x > 0) ? 1.0 : -1.0;
      t.u -= (uint64_t) (0x3c9 - e) << 52;
      return __builtin_fma (l, t.f, h * t.f);
    }

1. **The subnormal argument** `x = +-0x0.59af9a1194efep-1022` (bits
   `0x00059af9a1194efe` and `0x80059af9a1194efe`) has the same mantissa field
   but no leading one, so its value is not `1.59af9a1194efe * 2^e` and the
   exceptional result (`0x0003704833172951` to nearest, and so on) is wrong.
   The correctly rounded result is `0x0001c8c44abbe082` to nearest (and
   `...81` toward zero, `...82` upward for a positive argument). Wrong in all
   four modes, for both signs.

2. **`e = 1` and `e = 2`** (`x = 0x1.59af9a1194efep-1022` and
   `0x1.59af9a1194efep-1021`): the result is subnormal, and `h * t.f` is
   rounded to the grid of the subnormals before `l * t.f` is added, a double
   rounding. The exact value is `(0x1b824198b94a89 + 1/2 - 2^-54)` units of
   `2^(e - 1077)`, and rounding it once gives, for example,
   `0x000dc120cc5ca545` to nearest for `e = 2` where the C gives
   `0x000dc120cc5ca544`. Wrong to nearest for `e = 2` (both signs), upward for
   `e = 1` and `e = 2` (positive argument) and downward for `e = 1` and
   `e = 2` (negative argument).

The fix of both: atanpi's C guards the same case with `(e & 0x7ff) > 2`; the
same guard here, `(au << 12) == 0x59af9a1194efe000llu && (au >> 52) > 2`,
leaves these six arguments to the C's generic code. (The port instead computes
the exponents 1 and 2 from the integers, in `generic_exception` of
`src/asinpi/small.rs`.)

Reproducers (the C's result and the correct one in the four modes are in the
oracle's run: `asinpi_matches_core_math` and `modes::asinpi::*`).

What is shown and what is not: the wrong results above are shown (the oracle
run finds them and MPFR gives the port's result; the counts in
`tests/oracle/deviations.txt` are over the rows of the input set, which are not
deduplicated). The causes and the fixes named in this report were read from the
C and are argued, not shown: no patched copy of the C was run against the
oracle.

At upstream master 6dbc24a4 (2026-12-11; asinpi.c is the same as at the pin),
a reproducer that calls `cr_asinpi` on the six arguments in the four modes and
compares with MPFR's `mpfr_asinpi` finds 14 of the 24 results wrong: the four
modes of both subnormal arguments, and the six of `e = 1` and `e = 2` named
above. With the guard, the C gives MPFR's result for all 24, and the underflow
and inexact flags equal MPFR's with and without it (shown on those 24 calls
only, not on the oracle's input set; that the double rounding causes the errors
of `e = 1` and `e = 2` is still argued from the C). Reported to
core-math@inria.fr on 2026-12-13.
