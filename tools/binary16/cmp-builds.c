/* CORE-MATH's binary16 exp, log and sin built two ways (A: the oracle's flags, -mfma, which converts float to
   _Float16 with libgcc's __truncsfhf2; B: -march=x86-64-v3, vcvtps2ph with the rounding of MXCSR), run on every
   input in each rounding mode: results (NaN bits included) and the five flags compared. Built by cmp-builds.sh. */
#include <fenv.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#define D(n) _Float16 cr_##n##_A(_Float16); _Float16 cr_##n##_B(_Float16);
D(expf16) D(logf16) D(sinf16)
typedef _Float16 (*fn)(_Float16);
static const int modes[4] = {FE_TONEAREST, FE_UPWARD, FE_DOWNWARD, FE_TOWARDZERO};
static const char *mn[4] = {"nearest", "upward", "downward", "towardzero"};
int main(void) {
  fn fa[3] = {cr_expf16_A, cr_logf16_A, cr_sinf16_A}, fb[3] = {cr_expf16_B, cr_logf16_B, cr_sinf16_B};
  const char *nm[3] = {"expf16", "logf16", "sinf16"};
  const int all = FE_ALL_EXCEPT;
  int failed = 0;
  for (int f = 0; f < 3; f++) for (int m = 0; m < 4; m++) {
    long diffbits = 0, diffflags = 0;
    for (uint32_t u = 0; u < 65536; u++) {
      uint16_t h = (uint16_t)u; _Float16 x; memcpy(&x, &h, 2);
      uint16_t ra, rb; int fla, flb;
      if (fesetround(modes[m]) || feclearexcept(all)) return 2;
      volatile _Float16 ya = fa[f](x); fla = fetestexcept(all);
      if (feclearexcept(all)) return 2;
      volatile _Float16 yb = fb[f](x); flb = fetestexcept(all);
      if (fesetround(FE_TONEAREST)) return 2;
      _Float16 ta = ya, tb = yb; memcpy(&ra, &ta, 2); memcpy(&rb, &tb, 2);
      if (ra != rb) { diffbits++; if (diffbits <= 5) printf("%s %s x=%04x A=%04x B=%04x\n", nm[f], mn[m], h, ra, rb); }
      if (fla != flb) { diffflags++; if (diffflags <= 5) printf("%s %s x=%04x flagsA=%x flagsB=%x\n", nm[f], mn[m], h, fla, flb); }
    }
    if (diffbits || diffflags) failed = 1;
    printf("%s %s: result-bit differences %ld, flag differences %ld\n", nm[f], mn[m], diffbits, diffflags);
  }
  return failed;
}
