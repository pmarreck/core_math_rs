/* CORE-MATH's binary16 functions built two ways (A: the oracle's flags, -mfma, which converts float to
   _Float16 with libgcc's __truncsfhf2; B: -march=x86-64-v3, vcvtps2ph with the rounding of MXCSR), run on every
   input in each rounding mode: results (NaN bits included) and the five flags compared. Built by cmp-builds.sh. */
#include <fenv.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#define D(n) _Float16 cr_##n##_A(_Float16); _Float16 cr_##n##_B(_Float16);
#include "functions.h"
#undef D
typedef _Float16 (*fn)(_Float16);
static const int modes[4] = {FE_TONEAREST, FE_UPWARD, FE_DOWNWARD, FE_TOWARDZERO};
static const char *mn[4] = {"nearest", "upward", "downward", "towardzero"};
int main(void) {
  const struct { const char *name; fn a, b; } functions[] = {
#define D(n) {#n, cr_##n##_A, cr_##n##_B},
#include "functions.h"
#undef D
  };
  const int all = FE_ALL_EXCEPT;
  int failed = 0;
  for (size_t f = 0; f < sizeof functions / sizeof *functions; f++) for (int m = 0; m < 4; m++) {
    long diffbits = 0, diffflags = 0;
    for (uint32_t u = 0; u < 65536; u++) {
      uint16_t h = (uint16_t)u; _Float16 x; memcpy(&x, &h, 2);
      uint16_t ra, rb; int fla, flb;
      if (fesetround(modes[m]) || feclearexcept(all)) return 2;
      volatile _Float16 ya = functions[f].a(x); fla = fetestexcept(all);
      if (feclearexcept(all)) return 2;
      volatile _Float16 yb = functions[f].b(x); flb = fetestexcept(all);
      if (fesetround(FE_TONEAREST)) return 2;
      _Float16 ta = ya, tb = yb; memcpy(&ra, &ta, 2); memcpy(&rb, &tb, 2);
      if (ra != rb) { diffbits++; if (diffbits <= 5) printf("%s %s x=%04x A=%04x B=%04x\n", functions[f].name, mn[m], h, ra, rb); }
      if (fla != flb) { diffflags++; if (diffflags <= 5) printf("%s %s x=%04x flagsA=%x flagsB=%x\n", functions[f].name, mn[m], h, fla, flb); }
    }
    if (diffbits || diffflags) failed = 1;
    printf("%s %s: result-bit differences %ld, flag differences %ld\n", functions[f].name, mn[m], diffbits, diffflags);
  }
  return failed;
}
