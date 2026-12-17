/* Test-only: log2(1+x) and log10(1+x) correctly rounded to binary64 in each of
   the four rounding modes, with the exception flags IEEE 754 requires,
   computed with MPFR (4.2 or later). It is the independent adjudicator of the
   tests/oracle comparison of log2p1 and log10p1 with CORE-MATH's C
   (tests/oracle/adjudicate.rs): where the port and the C differ, MPFR says
   which is right. tests/core-math/check.sh builds it twice with the mpfr and
   gmp of Nix, once for each function (-DMPFR_LOGP1_FUNCTION=mpfr_log2p1 and
   mpfr_log10p1). No program of the crate contains it.

   Standard input: lines of one 16-digit hexadecimal word, the bits of x.
   Standard output: for each line, the same word followed by, for the rounding
   modes to nearest (ties to even), upward, downward and toward zero in that
   order, the bits of the result rounded to binary64 and the exception flags
   as a decimal number: 1 invalid, 2 divide by zero, 4 overflow, 8 underflow,
   16 inexact (the encoding of tests/oracle/oracle.c).

   The result and the flags are computed as tests/mpfr/pow.c computes them
   (its header says how: the exponent range of binary64, mpfr_subnormalize for
   a subnormal result, tininess after rounding with an unbounded exponent). A
   signaling NaN argument, which MPFR cannot represent, gives a NaN and
   invalid. */
#include <gmp.h>
#include <mpfr.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#ifndef MPFR_LOGP1_FUNCTION
#error "define MPFR_LOGP1_FUNCTION as mpfr_log2p1 or mpfr_log10p1"
#endif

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

/* The function of x in the MPFR rounding mode `mode`: the bits of the result, and the flags. */
static void evaluate(uint64_t xb, mpfr_rnd_t mode, uint64_t *bits, unsigned *flags) {
  *flags = 0;
  if (is_snan(xb)) {
    *bits = 0x7ff8000000000000ull;
    *flags = 1;
    return;
  }
  double x = from_bits(xb);
  mpfr_t a, r, u;
  mpfr_init2(a, 53);
  mpfr_init2(r, 53);
  mpfr_init2(u, 53);
  mpfr_set_d(a, x, MPFR_RNDN); /* exact: a 53-bit value in range */

  /* The result with binary64's exponent range, corrected for subnormals. */
  mpfr_set_emin(-1073);
  mpfr_set_emax(1024);
  mpfr_clear_flags();
  int ternary = MPFR_LOGP1_FUNCTION(r, a, mode);
  ternary = mpfr_subnormalize(r, ternary, mode);
  int invalid = mpfr_nanflag_p(), divby0 = mpfr_divby0_p(), overflow = mpfr_overflow_p();
  int inexact = ternary != 0;

  /* Tininess after rounding: the 53-bit rounding with an unbounded exponent. */
  mpfr_set_emin(mpfr_get_emin_min());
  mpfr_set_emax(mpfr_get_emax_max());
  mpfr_clear_flags();
  MPFR_LOGP1_FUNCTION(u, a, mode);
  /* |u| < 2^-1022, including a result below even MPFR's extended range. */
  int tiny = mpfr_underflow_p() || (mpfr_regular_p(u) && mpfr_get_exp(u) <= -1022);

  *bits = to_bits(mpfr_get_d(r, mode));
  if (invalid) *flags |= 1;
  if (divby0) *flags |= 2;
  if (overflow) *flags |= 4;
  if (tiny && inexact) *flags |= 8;
  if (inexact && !invalid) *flags |= 16;
  mpfr_clear(a);
  mpfr_clear(r);
  mpfr_clear(u);
}

int main(void) {
  unsigned long long xb;
  while (scanf("%16llx", &xb) == 1) {
    const mpfr_rnd_t modes[4] = {MPFR_RNDN, MPFR_RNDU, MPFR_RNDD, MPFR_RNDZ};
    printf("%016llx", xb);
    for (int i = 0; i < 4; i++) {
      uint64_t bits;
      unsigned flags;
      evaluate(xb, modes[i], &bits, &flags);
      printf(" %016llx %u", (unsigned long long)bits, flags);
    }
    printf("\n");
  }
  return 0;
}
