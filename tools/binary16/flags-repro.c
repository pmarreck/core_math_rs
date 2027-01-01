/* CORE-MATH binary16 exception flags. The exp, log and sin cases
   reproduce b438e5e4 defects fixed by 441f0ee7. The rsqrt cases
   exercise signed zero and NaN handling at 441f0ee7.
   Run bash tools/binary16/flags-repro.sh for the oracle build. */
#include <fenv.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
_Float16 cr_expf16(_Float16), cr_logf16(_Float16), cr_sinf16(_Float16), cr_rsqrtf16(_Float16);
static void show(const char *name, _Float16 (*f)(_Float16), uint16_t bits, const char *iee) {
  _Float16 x;
  memcpy(&x, &bits, 2);
  feclearexcept(FE_ALL_EXCEPT);
  volatile _Float16 r = f(x);
  int e = fetestexcept(FE_ALL_EXCEPT);
  uint16_t rb;
  _Float16 rr = r;
  memcpy(&rb, &rr, 2);
  printf("%s(%#06x) = %#06x raised:%s%s%s%s%s  IEEE 754 requires: %s\n", name, bits, rb,
         e & FE_INVALID ? " invalid" : "", e & FE_DIVBYZERO ? " divbyzero" : "", e & FE_OVERFLOW ? " overflow" : "",
         e & FE_UNDERFLOW ? " underflow" : "", e & FE_INEXACT ? " inexact" : "", iee);
}
int main(void) {
  show("cr_expf16", cr_expf16, 0x7e01, "nothing (a quiet NaN)");
  show("cr_expf16", cr_expf16, 0xffff, "nothing (a quiet NaN)");
  show("cr_expf16", cr_expf16, 0x7e00, "nothing (a quiet NaN)");
  show("cr_logf16", cr_logf16, 0x0000, "divbyzero (log(+0) = -inf)");
  show("cr_logf16", cr_logf16, 0x8000, "divbyzero (log(-0) = -inf)");
  show("cr_logf16", cr_logf16, 0xfe00, "nothing (a quiet NaN)");
  show("cr_sinf16", cr_sinf16, 0x7c00, "invalid (sin(+inf))");
  show("cr_sinf16", cr_sinf16, 0xfc00, "invalid (sin(-inf))");
  show("cr_sinf16", cr_sinf16, 0x7c01, "invalid (a signaling NaN)");
  show("cr_rsqrtf16", cr_rsqrtf16, 0x0000, "divbyzero (rsqrt(+0) = +inf)");
  show("cr_rsqrtf16", cr_rsqrtf16, 0x8000, "divbyzero (rsqrt(-0) = -inf)");
  show("cr_rsqrtf16", cr_rsqrtf16, 0xfe00, "nothing (a quiet NaN)");
  show("cr_rsqrtf16", cr_rsqrtf16, 0xffff, "nothing (a quiet NaN)");
  show("cr_rsqrtf16", cr_rsqrtf16, 0xfc01, "invalid (a signaling NaN)");
  return 0;
}
