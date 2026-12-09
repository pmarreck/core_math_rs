/* Test-only: pow correctly rounded to binary64 in each of the four rounding
   modes, with the exception flags IEEE 754 requires, computed with MPFR. It
   is the independent adjudicator of the tests/oracle comparison of pow with
   CORE-MATH's C (tests/oracle/adjudicate.rs): where the port and the C
   differ, MPFR says which is right. tests/core-math/check.sh builds it with
   the mpfr and gmp of Nix. No program of the crate contains it.

   Standard input: lines of two 16-digit hexadecimal words, the bits of x and
   of y. Standard output: for each line, the same two words followed by, for
   the rounding modes to nearest (ties to even), upward, downward and toward
   zero in that order, the bits of x^y rounded to binary64 and the exception
   flags as a decimal number: 1 invalid, 2 divide by zero, 4 overflow, 8
   underflow, 16 inexact (the encoding of tests/oracle/oracle.c).

   The result. MPFR rounds to the precision of the destination, 53 bits,
   within the exponent range it is given, which is set to binary64's (a
   nonzero double is m * 2^e with m in [0.5, 1) and e in [-1073, 1024] for
   MPFR, subnormals included); a subnormal result is then rounded to 53 bits
   first, a double rounding that mpfr_subnormalize, given the ternary value,
   corrects by rounding again to the bits a subnormal keeps. mpfr_pow is
   correctly rounded in each mode (MPFR's documented guarantee).

   The flags, mapped as upstream's check_worst_uni.c maps them (support/
   check_worst_uni.c of CORE-MATH): invalid and divide by zero are MPFR's NaN
   and divide-by-zero flags; overflow is MPFR's; inexact is the ternary value
   after mpfr_subnormalize (an overflow is inexact); underflow is tininess
   after rounding, as IEEE 754-2019 7.5 and `Status` define it (the result,
   rounded to 53 bits with an unbounded exponent range in the mode, is below
   2^-1022 in magnitude) together with an inexact result, so that an exact
   result raises none (MPFR itself raises underflow for an exact subnormal
   result; upstream clears it the same way). A signaling NaN argument, which
   MPFR cannot represent, gives a NaN and invalid, as upstream's pow_mpfr.c
   does. */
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

/* x^y in the MPFR rounding mode `mode`: the bits of the result, and the flags. */
static void pow_ieee(uint64_t xb, uint64_t yb, mpfr_rnd_t mode, uint64_t *bits, unsigned *flags) {
  *flags = 0;
  if (is_snan(xb) || is_snan(yb)) {
    *bits = 0x7ff8000000000000ull;
    *flags = 1;
    return;
  }
  double x = from_bits(xb), y = from_bits(yb);
  mpfr_t a, b, r, u;
  mpfr_init2(a, 53);
  mpfr_init2(b, 53);
  mpfr_init2(r, 53);
  mpfr_init2(u, 53);
  mpfr_set_d(a, x, MPFR_RNDN); /* exact: a 53-bit value in range */
  mpfr_set_d(b, y, MPFR_RNDN);

  /* The result with binary64's exponent range, corrected for subnormals. */
  mpfr_set_emin(-1073);
  mpfr_set_emax(1024);
  mpfr_clear_flags();
  int ternary = mpfr_pow(r, a, b, mode);
  ternary = mpfr_subnormalize(r, ternary, mode);
  int invalid = mpfr_nanflag_p(), divby0 = mpfr_divby0_p(), overflow = mpfr_overflow_p();
  int inexact = ternary != 0;

  /* Tininess after rounding: the 53-bit rounding with an unbounded exponent. */
  mpfr_set_emin(mpfr_get_emin_min());
  mpfr_set_emax(mpfr_get_emax_max());
  mpfr_clear_flags();
  mpfr_pow(u, a, b, mode);
  /* |u| < 2^-1022, including a result below even MPFR's extended range. */
  int tiny = mpfr_underflow_p() || (mpfr_regular_p(u) && mpfr_get_exp(u) <= -1022);

  *bits = to_bits(mpfr_get_d(r, mode));
  if (invalid) *flags |= 1;
  if (divby0) *flags |= 2;
  if (overflow) *flags |= 4;
  if (tiny && inexact) *flags |= 8;
  if (inexact && !invalid) *flags |= 16;
  mpfr_clear(a);
  mpfr_clear(b);
  mpfr_clear(r);
  mpfr_clear(u);
}

int main(void) {
  unsigned long long xb, yb;
  while (scanf("%16llx %16llx", &xb, &yb) == 2) {
    const mpfr_rnd_t modes[4] = {MPFR_RNDN, MPFR_RNDU, MPFR_RNDD, MPFR_RNDZ};
    printf("%016llx %016llx", xb, yb);
    for (int i = 0; i < 4; i++) {
      uint64_t bits;
      unsigned flags;
      pow_ieee(xb, yb, modes[i], &bits, &flags);
      printf(" %016llx %u", (unsigned long long)bits, flags);
    }
    printf("\n");
  }
  return 0;
}
