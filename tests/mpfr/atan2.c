/* Test-only: atan2 correctly rounded to binary64 in each of the four rounding
   modes, computed with MPFR. It is the independent reference for the table of
   known inputs in src/atan2/known.rs (the inputs on which CORE-MATH's atan2
   gives up); tests/core-math/check.sh builds it with the mpfr and gmp of Nix.
   No program of the crate contains it.

   Standard input: lines of two 16-digit hexadecimal words, the bits of y and
   of x. Standard output: for each line, the same two words followed by the
   bits of atan2(y, x) rounded to nearest (ties to even), upward, downward and
   toward zero, in that order.

   Why this is the binary64 result in every case. MPFR rounds to the precision
   of the destination, 53 bits, within the exponent range it is given. The
   exponent range is set to binary64's (a nonzero double is m * 2^e with m in
   [0.5, 1) and e in [-1073, 1024] for MPFR, subnormals included), so the
   result of mpfr_atan2 would overflow and underflow as a double does, but
   MPFR rounds a subnormal result to 53 bits first, which is a double
   rounding. mpfr_subnormalize, given the ternary value of that operation,
   rounds the result again to the bits a subnormal keeps, correcting it, and
   the final mpfr_get_d is then exact. mpfr_atan2 itself is correctly rounded
   in each mode (MPFR's documented guarantee), so nothing here depends on
   CORE-MATH's arithmetic. */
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

/* atan2(y, x) rounded to binary64 in the MPFR rounding mode `mode`. */
static double atan2_rounded(double y, double x, mpfr_rnd_t mode) {
  mpfr_t ry, rx, r;
  mpfr_init2(ry, 53);
  mpfr_init2(rx, 53);
  mpfr_init2(r, 53);
  mpfr_set_d(ry, y, MPFR_RNDN); /* exact: both are 53-bit values in range */
  mpfr_set_d(rx, x, MPFR_RNDN);
  int ternary = mpfr_atan2(r, ry, rx, mode);
  mpfr_subnormalize(r, ternary, mode);
  double result = mpfr_get_d(r, mode);
  mpfr_clear(ry);
  mpfr_clear(rx);
  mpfr_clear(r);
  return result;
}

int main(void) {
  mpfr_set_emin(-1073);
  mpfr_set_emax(1024);
  unsigned long long yb, xb;
  while (scanf("%16llx %16llx", &yb, &xb) == 2) {
    double y = from_bits(yb), x = from_bits(xb);
    const mpfr_rnd_t modes[4] = {MPFR_RNDN, MPFR_RNDU, MPFR_RNDD, MPFR_RNDZ};
    printf("%016llx %016llx", yb, xb);
    for (int i = 0; i < 4; i++)
      printf(" %016llx", (unsigned long long)to_bits(atan2_rounded(y, x, modes[i])));
    printf("\n");
  }
  return 0;
}
