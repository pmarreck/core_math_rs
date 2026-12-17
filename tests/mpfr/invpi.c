/* Test-only: atanpi, asinpi, acospi and atan2pi correctly rounded to binary64
   in each of the four rounding modes, with the exception flags IEEE 754
   requires, computed with MPFR (4.3 or later). It is the independent
   adjudicator of the tests/oracle comparison of those ports with CORE-MATH's C
   (tests/oracle/adjudicate.rs): where the port and the C differ, MPFR says
   which is right. tests/core-math/oracle-build.sh builds one program for each
   function (-DFUNCTION=atanpi and so on, -DARITY=2 for atan2pi) with the mpfr and gmp of Nix. No
   program of the crate contains it.

   Standard input: lines of one (two for atan2pi: y, then x) 16-digit
   hexadecimal words, the bits of the arguments. Standard output: for each
   line, the same words followed by, for the rounding modes to nearest (ties to
   even), upward, downward and toward zero in that order, the bits of the
   result rounded to binary64 and the exception flags as a decimal number: 1
   invalid, 2 divide by zero, 4 overflow, 8 underflow, 16 inexact (the
   encoding of tests/oracle/oracle.c).

   The result. MPFR rounds to the precision of the destination, 53 bits, within
   the exponent range it is given, which is set to binary64's; a subnormal
   result is then rounded to 53 bits first, a double rounding that
   mpfr_subnormalize, given the ternary value, corrects.

   The flags, as upstream's check_worst_uni.c maps them: invalid is MPFR's NaN
   flag; inexact is the ternary value after mpfr_subnormalize; underflow is
   tininess after rounding, as IEEE 754-2019 7.5 and `Status` define it (the
   result rounded to 53 bits with an unbounded exponent range in the mode is
   below 2^-1022 in magnitude), together with an inexact result. A signaling
   NaN argument, which MPFR cannot represent, gives a NaN and invalid. The
   functions that are exact (atanpi of an infinity, of 1; asinpi of 1; acospi
   of 1 and -1; the exact atan2pi cases) are MPFR's own ternary value: it knows
   when its result is exact. */
#include <gmp.h>
#include <mpfr.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#ifndef FUNCTION
#error "compile with -DFUNCTION=atanpi (or asinpi, acospi; atan2pi with -DARITY=2)"
#endif
#define CAT(a, b) CAT_(a, b)
#define CAT_(a, b) a##b
#define FN CAT(mpfr_, FUNCTION)
#ifndef ARITY
#define ARITY 1
#endif
#define IS_ATAN2PI (ARITY == 2)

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

/* Evaluates FUNCTION at the arguments `a` and `b` (the second only for atan2pi). */
static int evaluate(mpfr_ptr r, mpfr_srcptr a, mpfr_srcptr b, mpfr_rnd_t mode) {
#if ARITY == 2
  return FN(r, a, b, mode);
#else
  (void)b;
  return FN(r, a, mode);
#endif
}

/* The result in the MPFR rounding mode `mode`: the bits, and the flags. */
static void compute(uint64_t xb, uint64_t yb, mpfr_rnd_t mode, uint64_t *bits, unsigned *flags) {
  *flags = 0;
  if (is_snan(xb) || (IS_ATAN2PI && is_snan(yb))) {
    *bits = 0x7ff8000000000000ull;
    *flags = 1;
    return;
  }
  mpfr_t a, b, r, u;
  mpfr_init2(a, 53);
  mpfr_init2(b, 53);
  mpfr_init2(r, 53);
  mpfr_init2(u, 53);
  mpfr_set_d(a, from_bits(xb), MPFR_RNDN); /* exact */
  mpfr_set_d(b, from_bits(yb), MPFR_RNDN);

  mpfr_set_emin(-1073);
  mpfr_set_emax(1024);
  mpfr_clear_flags();
  int ternary = evaluate(r, a, b, mode);
  ternary = mpfr_subnormalize(r, ternary, mode);
  int invalid = mpfr_nanflag_p(), divby0 = mpfr_divby0_p(), overflow = mpfr_overflow_p();
  int inexact = ternary != 0;

  /* Tininess after rounding: the 53-bit rounding with an unbounded exponent. */
  mpfr_set_emin(mpfr_get_emin_min());
  mpfr_set_emax(mpfr_get_emax_max());
  mpfr_clear_flags();
  evaluate(u, a, b, mode);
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
  unsigned long long xb, yb = 0;
  for (;;) {
    if (scanf("%16llx", &xb) != 1) break;
    if (IS_ATAN2PI && scanf("%16llx", &yb) != 1) break;
    const mpfr_rnd_t modes[4] = {MPFR_RNDN, MPFR_RNDU, MPFR_RNDD, MPFR_RNDZ};
    if (IS_ATAN2PI)
      printf("%016llx %016llx", xb, yb);
    else
      printf("%016llx", xb);
    for (int i = 0; i < 4; i++) {
      uint64_t bits;
      unsigned flags;
      compute(xb, yb, modes[i], &bits, &flags);
      printf(" %016llx %u", (unsigned long long)bits, flags);
    }
    printf("\n");
  }
  return 0;
}
