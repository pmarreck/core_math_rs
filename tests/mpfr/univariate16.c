/* Test-only: a function of one binary16 argument (mpfr_exp, mpfr_log, mpfr_sin,
   ...) correctly rounded to binary16 in each of the four rounding modes, with
   the exception flags IEEE 754 requires, computed with MPFR (4.2 or later). It
   is the independent adjudicator of the tests/oracle16 comparison of the
   binary16 ports with CORE-MATH's C: where the port and the C differ, MPFR says
   which is right, and the C is held to it on every input. tests/core-math/
   oracle-build.sh builds it once for each function (-DMPFR_FUNCTION=mpfr_exp and
   so on). No program of the crate contains it.

   Standard input: lines of one 4-digit hexadecimal word, the bits of x.
   Standard output: for each line, the same word followed by, for the rounding
   modes to nearest (ties to even), upward, downward and toward zero in that
   order, the bits of the result rounded to binary16 and the exception flags as
   a decimal number: 1 invalid, 2 divide by zero, 4 overflow, 8 underflow, 16
   inexact (the encoding of tests/oracle/oracle.c).

   The result and the flags are computed as tests/mpfr/univariate32.c computes
   them for binary32, with binary16's precision (11 bits) and exponent range:
   mpfr_subnormalize for a subnormal result, tininess after rounding with an
   unbounded exponent. A signaling NaN argument, which MPFR cannot represent,
   gives a NaN and invalid; a quiet NaN argument gives itself and raises
   nothing; the results for an infinity are MPFR's (the limit, or invalid). */
#include <gmp.h>
#include <mpfr.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#ifndef MPFR_FUNCTION
#error "define MPFR_FUNCTION as mpfr_exp, mpfr_log, mpfr_sin, ..."
#endif

static _Float16 from_bits(uint16_t bits) {
  _Float16 f;
  memcpy(&f, &bits, sizeof f);
  return f;
}

static uint16_t to_bits(_Float16 f) {
  uint16_t bits;
  memcpy(&bits, &f, sizeof bits);
  return bits;
}

static int is_nan(uint16_t bits) {
  return (bits & 0x7c00u) == 0x7c00u && (bits & 0x03ffu) != 0;
}

static int is_snan(uint16_t bits) { return is_nan(bits) && !(bits & 0x0200u); }

/* The function of x in the MPFR rounding mode `mode`: the bits of the result, and the flags. */
static void evaluate(uint16_t xb, mpfr_rnd_t mode, uint16_t *bits, unsigned *flags) {
  *flags = 0;
  if (is_snan(xb)) {
    *bits = 0x7e00u;
    *flags = 1;
    return;
  }
  if (is_nan(xb)) {
    /* A quiet NaN gives itself, silently (MPFR would raise its NaN flag on the
       conversion). */
    *bits = xb;
    return;
  }
  mpfr_t a, r, u;
  mpfr_init2(a, 11);
  mpfr_init2(r, 11);
  mpfr_init2(u, 11);
  mpfr_set_d(a, (double)from_bits(xb), MPFR_RNDN); /* exact: an 11-bit value in range */

  /* The result with binary16's exponent range, corrected for subnormals. */
  mpfr_set_emin(-23);
  mpfr_set_emax(16);
  mpfr_clear_flags();
  int ternary = MPFR_FUNCTION(r, a, mode);
  ternary = mpfr_subnormalize(r, ternary, mode);
  int invalid = mpfr_nanflag_p(), divby0 = mpfr_divby0_p(), overflow = mpfr_overflow_p();
  int inexact = ternary != 0;

  /* Tininess after rounding: the 11-bit rounding with an unbounded exponent. */
  mpfr_set_emin(mpfr_get_emin_min());
  mpfr_set_emax(mpfr_get_emax_max());
  mpfr_clear_flags();
  MPFR_FUNCTION(u, a, mode);
  /* |u| < 2^-14, including a result below even MPFR's extended range. */
  int tiny = mpfr_underflow_p() || (mpfr_regular_p(u) && mpfr_get_exp(u) <= -14);

  /* r has at most 11 significant bits and is in binary16's range: the double and the
     _Float16 are exact (a NaN result is the default NaN, an infinity and a zero are kept). */
  *bits = mpfr_nan_p(r) ? 0x7e00u : to_bits((_Float16)mpfr_get_d(r, mode));
#ifdef RECIPROCAL_ROOT
  /* Like CORE-MATH's rsqrtf16_mpfr.c, restore the sign of 1/sqrt(-0).
     mpfr_rec_sqrt gives +inf for either zero. Keep MPFR's flags. */
  if (xb == 0x8000u && *bits == 0x7c00u) *bits = 0xfc00u;
#endif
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
  unsigned xb;
  while (scanf("%4x", &xb) == 1) {
    const mpfr_rnd_t modes[4] = {MPFR_RNDN, MPFR_RNDU, MPFR_RNDD, MPFR_RNDZ};
    printf("%04x", xb);
    for (int i = 0; i < 4; i++) {
      uint16_t bits;
      unsigned flags;
      evaluate((uint16_t)xb, modes[i], &bits, &flags);
      printf(" %04x %u", bits, flags);
    }
    printf("\n");
  }
  return 0;
}
