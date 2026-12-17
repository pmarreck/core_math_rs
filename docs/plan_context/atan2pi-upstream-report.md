# atan2pi: where CORE-MATH's C raises the wrong underflow flag

What was run: the oracle compares the port with the pinned C (`src/binary64/atan2pi`)
in each of the four rounding modes on 26,468,088 rows of its input set (the
worst-case file, the special values, the random inputs, and the pairs of atan2
whose quotient is near 2^-1022; the rows are not deduplicated, and 23,259,307 of
them are distinct), and, on every row where they differ in the result or the
flags, asks the test-only MPFR program `tests/mpfr/invpi.c`.

Shown by that run:

- The results of the C equal the port's on every row in every mode, and MPFR's
  wherever it was asked (`c_wrong_result=0`, `mismatches=0`).
- The flags of the C differ from MPFR's, and the port's equal MPFR's, only in
  the underflow flag. The counts over the rows are in
  `tests/oracle/deviations.txt` (nearest 35,969, of which 26,554 raise
  underflow where MPFR does not and 9,415 miss it; upward 31,111: 26,410 and
  4,701; downward 4,714 missing; toward zero 4,362 missing). Some inputs repeat:
  the run's dump of deviations, deduplicated on the inputs, has 28,969 distinct
  inputs to nearest (26,554 and 2,415), 27,611 upward (26,410 and 1,201), 1,214
  downward and 1,242 toward zero. Every input of a missing underflow there has a
  result below 2^-1022, and every input of a spurious one a normal result.
- Examples from the dump (nearest): `atan2pi(0x1p-367, 0x1p-27)` has the C raise
  underflow and inexact, MPFR inexact only; `atan2pi(0x0.4p-1022, 0x1.8p-4)`
  has the result `0x000d94caf3dbdb02` (subnormal), where the C raises inexact
  and MPFR underflow and inexact.

Not shown (argued from reading the C, not checked by an instrumented run):

- Why the underflow is missing on those results below 2^-1022: the last step of
  `tint_tod` multiplies by `ldexp (1.0, ex - 1)`, which is the one step that
  could raise it, and for these results it may be exact. The fix would be to
  raise the flag in the subnormal branch of `tint_tod`.
- The spurious underflow is on quotients near 2^-340, where the fast path forms
  products of order 2^-1020; its guard `-341 <= ey - ex` may be one binade too
  wide. No fix was tried.

The C never gave up on any row of the input set (`aborts=0`); that says nothing
about other inputs.

At upstream master 6dbc24a4 (2026-12-11; atan2pi.c is the same as at the pin),
a reproducer that calls `cr_atan2pi` in the four modes on the two examples above
and on `atan2pi(0x0.4p-1022, 0x1.5555555555555p-4)` and compares with MPFR's
`mpfr_atan2pi` finds every result right and the underflow flag different on 6
of the 12 calls: spurious to nearest and upward for the first, missing to
nearest and upward for the second and to nearest, downward and toward zero for
the third. Reported to core-math@inria.fr on 2026-12-13.
