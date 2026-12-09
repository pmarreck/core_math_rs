/* Test-only: sinpi, cospi and tanpi correctly rounded to binary64 in each of
   the four rounding modes, computed with MPFR (4.2 or later). It is the
   independent reference for the places where the port and CORE-MATH's C differ
   (see docs/plan_context/trigpi-c-deviations.md). No program of the crate
   contains it.

   Usage: trigpi sinpi|cospi|tanpi
   Standard input: one 16-digit hexadecimal word per line, the bits of x.
   Standard output: for each line, the word followed by the bits of f(x)
   rounded to nearest (ties to even), upward, downward and toward zero, in that
   order, and then the MPFR flags the nearest computation raised, as the letters
   I (invalid), Z (division by zero), O (overflow), U (underflow, after
   rounding) and X (inexact), or - for none.

   The exponent range is set to binary64's and mpfr_subnormalize corrects the
   double rounding of a subnormal result, as in tests/mpfr/atan2.c. */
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

typedef int (*function_t)(mpfr_ptr, mpfr_srcptr, mpfr_rnd_t);

static double evaluate(function_t f, double x, mpfr_rnd_t mode) {
  mpfr_t rx, r;
  mpfr_init2(rx, 53);
  mpfr_init2(r, 53);
  mpfr_set_d(rx, x, MPFR_RNDN);
  int ternary = f(r, rx, mode);
  mpfr_subnormalize(r, ternary, mode);
  double result = mpfr_get_d(r, mode);
  mpfr_clear(rx);
  mpfr_clear(r);
  return result;
}

int main(int argc, char **argv) {
  if (argc != 2) return 2;
  function_t f = !strcmp(argv[1], "sinpi") ? mpfr_sinpi
               : !strcmp(argv[1], "cospi") ? mpfr_cospi
               : !strcmp(argv[1], "tanpi") ? mpfr_tanpi : 0;
  if (!f) return 2;
  mpfr_set_emin(-1073);
  mpfr_set_emax(1024);
  mpfr_rnd_t modes[4] = {MPFR_RNDN, MPFR_RNDU, MPFR_RNDD, MPFR_RNDZ};
  unsigned long long word;
  while (scanf("%llx", &word) == 1) {
    double x = from_bits(word);
    printf("%016llx", word);
    mpfr_clear_flags();
    for (int i = 0; i < 4; i++) {
      if (i > 0) mpfr_clear_flags();
      printf(" %016llx", (unsigned long long)to_bits(evaluate(f, x, modes[i])));
      if (i == 0) {
        char flags[8];
        int n = 0;
        if (mpfr_nanflag_p()) flags[n++] = 'I';
        if (mpfr_divby0_p()) flags[n++] = 'Z';
        if (mpfr_overflow_p()) flags[n++] = 'O';
        if (mpfr_underflow_p()) flags[n++] = 'U';
        if (mpfr_inexflag_p()) flags[n++] = 'X';
        if (!n) flags[n++] = '-';
        flags[n] = 0;
        printf(" %s", flags);
      }
    }
    printf("\n");
  }
  return 0;
}
