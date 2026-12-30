/* Test-only: a function of two binary32 arguments (atan2f, atan2pif, hypotf, powf, compoundf)
   correctly rounded to binary32 in each of the four rounding modes, with the exception flags IEEE
   754 requires, computed with MPFR (4.2 or later; atan2pif needs mpfr_atan2pi). It is the
   independent adjudicator of the tests/oracle32 comparison of the binary32 ports with CORE-MATH's C
   and the reference the tables of exception flags are checked against. tests/core-math/oracle-build.sh
   builds it once for each function (-DBIVARIATE_atan2f and so on). No program of the crate contains
   it.

   Standard input: lines of two 8-digit hexadecimal words, the bits of the first and the second
   argument in the C's order (atan2f(y, x), powf(x, y), compoundf(x, y)). Standard output: for
   each line, the same two words followed by, for the rounding modes to nearest (ties to even),
   upward, downward and toward zero in that order, the bits of the result rounded to binary32 and
   the exception flags as a decimal number: 1 invalid, 2 divide by zero, 4 overflow, 8 underflow,
   16 inexact (the encoding of tests/oracle/oracle.c).

   The result and the flags are computed as tests/mpfr/univariate32.c computes them, with
   binary32's exponent range: mpfr_subnormalize for a subnormal result, tininess after rounding
   with an unbounded exponent. NaNs: a signaling NaN argument, which MPFR cannot represent, gives a
   NaN and invalid, whatever the other argument; a NaN result with a NaN argument is silent (MPFR
   raises its NaN flag there), and one without is invalid. The NaN results are 0x7fc00000: the
   tests take any NaN for any NaN.

   compoundf(x, y) is (1 + x)^y: 1 + x is exact in 320 bits for a float x, and mpfr_pow of it
   rounds once. The special values follow IEEE 754-2019 9.2.1 for compound and C's pow for the
   rest: x < -1 is invalid (also for y = 0 and y = +-inf, but not for a quiet NaN y); a zero x
   gives 1 for any y that is not a signaling NaN; y = 0 gives 1 for x >= -1 and a quiet NaN x;
   x = -1 is a pow of +0, which divides by zero for a finite y < 0. */
#include <gmp.h>
#include <mpfr.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#if defined(BIVARIATE_atan2f)
#define COMPUTE(r, a, b, mode) mpfr_atan2(r, a, b, mode)
#elif defined(BIVARIATE_atan2pif)
#define COMPUTE(r, a, b, mode) mpfr_atan2pi(r, a, b, mode)
#elif defined(BIVARIATE_hypotf)
#define COMPUTE(r, a, b, mode) mpfr_hypot(r, a, b, mode)
#elif defined(BIVARIATE_powf)
#define COMPUTE(r, a, b, mode) mpfr_pow(r, a, b, mode)
#elif defined(BIVARIATE_compoundf)
#define COMPUTE(r, a, b, mode) compound(r, a, b, mode)
#else
#error "define BIVARIATE_atan2f, BIVARIATE_atan2pif, BIVARIATE_hypotf, BIVARIATE_powf or BIVARIATE_compoundf"
#endif

static float from_bits(uint32_t bits) {
  float f;
  memcpy(&f, &bits, sizeof f);
  return f;
}

static uint32_t to_bits(float f) {
  uint32_t bits;
  memcpy(&bits, &f, sizeof bits);
  return bits;
}

static int is_nan(uint32_t bits) {
  return (bits & 0x7f800000u) == 0x7f800000u && (bits & 0x007fffffu) != 0;
}

static int is_snan(uint32_t bits) { return is_nan(bits) && !(bits & 0x00400000u); }

#ifdef BIVARIATE_compoundf
/* (1 + x)^y for x >= -1 (a NaN or an infinity x included), with the special values above. For
   x < -1 the caller has handled the invalid case. The first argument is x; `a` holds 1 + x in
   `plus`. */
static int compound(mpfr_ptr r, mpfr_srcptr x, mpfr_srcptr y, mpfr_rnd_t mode) {
  mpfr_t plus;
  mpfr_init2(plus, 320);
  int exact = mpfr_add_ui(plus, x, 1, MPFR_RNDN);
  (void)exact; /* zero for a float x: 1 + x needs at most 277 bits; NaN and infinities are exact */
  int ternary = mpfr_pow(r, plus, y, mode);
  mpfr_clear(plus);
  return ternary;
}
#endif

/* The function at `a` and `b` in the MPFR rounding mode `mode`, with its ternary value in
   *ternary. *decided is 1 when the result is a rule that MPFR's own evaluation does not give
   (compound's special values): then *invalid says whether the rule is an invalid operation. */
static void evaluate(mpfr_ptr r, mpfr_srcptr a, mpfr_srcptr b, mpfr_rnd_t mode, int *ternary,
                     int *decided, int *invalid) {
  *decided = 0;
  *invalid = 0;
#ifdef BIVARIATE_compoundf
  if (mpfr_zero_p(a)) { /* compound(+-0, y) is 1 */
    *ternary = mpfr_set_ui(r, 1, mode);
    *decided = 1;
    return;
  }
  int below = !mpfr_nan_p(a) && mpfr_cmp_si(a, -1) < 0; /* x < -1, -inf included */
  if (mpfr_zero_p(b)) { /* compound(x, 0) is 1 for x >= -1 or a quiet NaN, and invalid below */
    *decided = 1;
    *ternary = 0;
    if (below) {
      mpfr_set_nan(r);
      *invalid = 1;
    } else {
      mpfr_set_ui(r, 1, mode);
    }
    return;
  }
  if (mpfr_nan_p(a) || mpfr_nan_p(b)) { /* a quiet NaN: propagated, silent */
    mpfr_set_nan(r);
    *decided = 1;
    *ternary = 0;
    return;
  }
  if (below) { /* rule (g) */
    mpfr_set_nan(r);
    *decided = 1;
    *ternary = 0;
    *invalid = 1;
    return;
  }
#endif
  *ternary = COMPUTE(r, a, b, mode);
}

/* The function in the MPFR rounding mode `mode`: the bits of the result, and the flags. */
static void compute(uint32_t xb, uint32_t yb, mpfr_rnd_t mode, uint32_t *bits, unsigned *flags) {
  *flags = 0;
  if (is_snan(xb) || is_snan(yb)) {
    *bits = 0x7fc00000u;
    *flags = 1;
    return;
  }
  mpfr_t a, b, r, u;
  mpfr_init2(a, 24);
  mpfr_init2(b, 24);
  mpfr_init2(r, 24);
  mpfr_init2(u, 24);
  mpfr_set_flt(a, from_bits(xb), MPFR_RNDN); /* exact: a 24-bit value in range */
  mpfr_set_flt(b, from_bits(yb), MPFR_RNDN);
  int argument_nan = is_nan(xb) || is_nan(yb);

  /* The result with binary32's exponent range, corrected for subnormals. */
  mpfr_set_emin(-148);
  mpfr_set_emax(128);
  mpfr_clear_flags();
  int ternary, decided, forced_invalid;
  evaluate(r, a, b, mode, &ternary, &decided, &forced_invalid);
  ternary = mpfr_subnormalize(r, ternary, mode);
  int invalid = decided ? forced_invalid : mpfr_nanflag_p();
  int divby0 = !decided && mpfr_divby0_p(), overflow = !decided && mpfr_overflow_p();
  int inexact = ternary != 0;
  /* A NaN result beside a quiet NaN argument is a propagated NaN: silent (MPFR raises its flag). */
  if (!decided && argument_nan && mpfr_nan_p(r)) invalid = 0;
  /* The pow of a zero with an infinite exponent is an exact limit: no division by zero. */
  if (mpfr_inf_p(b)) divby0 = 0;

  /* Tininess after rounding: the 24-bit rounding with an unbounded exponent. */
  mpfr_set_emin(mpfr_get_emin_min());
  mpfr_set_emax(mpfr_get_emax_max());
  mpfr_clear_flags();
  evaluate(u, a, b, mode, &ternary, &decided, &forced_invalid);
  /* |u| < 2^-126, including a result below even MPFR's extended range. */
  int tiny = mpfr_underflow_p() || (mpfr_regular_p(u) && mpfr_get_exp(u) <= -126);

  *bits = mpfr_nan_p(r) ? 0x7fc00000u : to_bits(mpfr_get_flt(r, mode));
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
  unsigned xb, yb;
  while (scanf("%8x %8x", &xb, &yb) == 2) {
    const mpfr_rnd_t modes[4] = {MPFR_RNDN, MPFR_RNDU, MPFR_RNDD, MPFR_RNDZ};
    printf("%08x %08x", xb, yb);
    for (int i = 0; i < 4; i++) {
      uint32_t bits;
      unsigned flags;
      compute(xb, yb, modes[i], &bits, &flags);
      printf(" %08x %u", bits, flags);
    }
    printf("\n");
  }
  return 0;
}
