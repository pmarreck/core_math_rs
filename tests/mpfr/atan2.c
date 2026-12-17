/* Test-only: atan2 correctly rounded to binary64 in each of the four rounding
   modes, with the exception flags IEEE 754 requires, computed with MPFR. It is
   the independent reference for the table of known inputs in
   src/atan2/known.rs (the inputs on which CORE-MATH's atan2 gave up), for the
   results of atan2 where the C gives up (tests/oracle), and the adjudicator of
   the comparison of atan2 with CORE-MATH's C (tests/oracle/adjudicate.rs):
   where the port and the C differ, MPFR says which is right.
   tests/core-math/check.sh builds it with the mpfr and gmp of Nix. No program
   of the crate contains it.

   Standard input: lines of two 16-digit hexadecimal words, the bits of y and
   of x. Standard output: for each line, the same two words followed by, for
   the rounding modes to nearest (ties to even), upward, downward and toward
   zero in that order, the bits of atan2(y, x) rounded to binary64 and the
   exception flags as a decimal number: 1 invalid, 2 divide by zero, 4
   overflow, 8 underflow, 16 inexact (the encoding of tests/oracle/oracle.c).

   The result. MPFR rounds to the precision of the destination, 53 bits,
   within the exponent range it is given, which is set to binary64's (a
   nonzero double is m * 2^e with m in [0.5, 1) and e in [-1073, 1024] for
   MPFR, subnormals included); a subnormal result is then rounded to 53 bits
   first, a double rounding that mpfr_subnormalize, given the ternary value,
   corrects by rounding again to the bits a subnormal keeps. mpfr_atan2 is
   correctly rounded in each mode (MPFR's documented guarantee), so nothing
   here depends on CORE-MATH's arithmetic.

   The flags, mapped as upstream's check_worst_uni.c maps them (support/
   check_worst_uni.c of CORE-MATH): invalid is MPFR's NaN flag; overflow is
   MPFR's (atan2 never overflows); inexact is the ternary value after
   mpfr_subnormalize; underflow is tininess after rounding, as IEEE 754-2019
   7.5 and `Status` define it (the result, rounded to 53 bits with an
   unbounded exponent range in the mode, is below 2^-1022 in magnitude)
   together with an inexact result, so that an exact result raises none. A
   signaling NaN argument, which MPFR cannot represent, gives a NaN and
   invalid, as upstream's atan2_mpfr.c does. */
#include <gmp.h>
#include <mpfr.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static double from_bits(uint64_t bits) {
  double d;
  memcpy(&d, &bits, sizeof d);
  return d;
}

static uint64_t to_bits(double d) {
  uint64_t bits;
  memcpy(&bits, &d, sizeof bits);
  return bits;
}

static int is_snan(uint64_t bits) {
  return (bits & 0x7ff0000000000000ull) == 0x7ff0000000000000ull &&
         (bits & 0x000fffffffffffffull) != 0 && !(bits & 0x0008000000000000ull);
}

/* atan2(y, x) in the MPFR rounding mode `mode`: the bits of the result, and the flags. */
static void atan2_ieee(uint64_t yb, uint64_t xb, mpfr_rnd_t mode, uint64_t *bits, unsigned *flags) {
  *flags = 0;
  if (is_snan(yb) || is_snan(xb)) {
    *bits = 0x7ff8000000000000ull;
    *flags = 1;
    return;
  }
  double y = from_bits(yb), x = from_bits(xb);
  mpfr_t ry, rx, r, u;
  mpfr_init2(ry, 53);
  mpfr_init2(rx, 53);
  mpfr_init2(r, 53);
  mpfr_init2(u, 53);
  mpfr_set_d(ry, y, MPFR_RNDN); /* exact: both are 53-bit values in range */
  mpfr_set_d(rx, x, MPFR_RNDN);

  /* The result with binary64's exponent range, corrected for subnormals. */
  mpfr_set_emin(-1073);
  mpfr_set_emax(1024);
  mpfr_clear_flags();
  int ternary = mpfr_atan2(r, ry, rx, mode);
  ternary = mpfr_subnormalize(r, ternary, mode);
  int invalid = mpfr_nanflag_p(), overflow = mpfr_overflow_p();
  int inexact = ternary != 0;

  /* Tininess after rounding: the 53-bit rounding with an unbounded exponent. */
  mpfr_set_emin(mpfr_get_emin_min());
  mpfr_set_emax(mpfr_get_emax_max());
  mpfr_clear_flags();
  mpfr_atan2(u, ry, rx, mode);
  /* |u| < 2^-1022, including a result below even MPFR's extended range. */
  int tiny = mpfr_underflow_p() || (mpfr_regular_p(u) && mpfr_get_exp(u) <= -1022);

  *bits = to_bits(mpfr_get_d(r, mode));
  if (invalid) *flags |= 1;
  if (overflow) *flags |= 4;
  if (tiny && inexact) *flags |= 8;
  if (inexact && !invalid) *flags |= 16;
  mpfr_clear(ry);
  mpfr_clear(rx);
  mpfr_clear(r);
  mpfr_clear(u);
}

int main(void) {
  unsigned long long yb, xb;
  while (scanf("%16llx %16llx", &yb, &xb) == 2) {
    const mpfr_rnd_t modes[4] = {MPFR_RNDN, MPFR_RNDU, MPFR_RNDD, MPFR_RNDZ};
    printf("%016llx %016llx", yb, xb);
    for (int i = 0; i < 4; i++) {
      uint64_t bits;
      unsigned flags;
      atan2_ieee(yb, xb, modes[i], &bits, &flags);
      printf(" %016llx %u", (unsigned long long)bits, flags);
    }
    printf("\n");
  }
  return 0;
}
