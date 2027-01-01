# Two exception flags in CORE-MATH’s binary16 reciprocal square root

At CORE-MATH revision `441f0ee772d5643ff21b223ebdaf320505302694`,
`cr_rsqrtf16` misses division by zero for negative zero and raises invalid
for every negative quiet NaN. The same **513 inputs** disagree in each of
the four rounding modes. The returned values agree when NaNs are compared
by class.

| Input bits | Result | Observed flags | Expected flags |
| --- | --- | --- | --- |
| `0x0000` (+0) | +∞ | Division by zero | Division by zero |
| `0x8000` (−0) | −∞ | None | Division by zero |
| `0xfe00` through `0xffff` (512 quiet NaNs) | Quiet NaN | Invalid | None |
| `0xfc01` through `0xfdff` (511 signaling NaNs) | Quiet NaN | Invalid | Invalid |

## Reproduction

In `src/binary16/rsqrt/rsqrtf16.c`, line 594 returns the constant
`minus_inf.f` for negative zero. Returning the constant raises no flag.
For every other input with the sign bit set, the same line adds `nan.f`.
Its encoding on line 587 is `0x7c01`, a signaling NaN. Adding it raises
invalid even if the input NaN was already quiet.

Compile that source separately from the caller. The checks used GCC 16.2.0
on x86-64 Linux with `-O2 -fno-fast-math -frounding-math -ffp-contract=off`
and separate builds with `-mfma` and `-march=x86-64-v3`. Link with `-lm`.
The caller below checks the two discrepancies and two controls.
It exits with status 1 if any flags differ, 2 if the environment
cannot be set up, or 0 if all checks pass.

```c
#include <fenv.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

_Float16 cr_rsqrtf16(_Float16);
_Static_assert(sizeof(_Float16) == sizeof(uint16_t), "binary16");

int main(void) {
    const int modes[] = {FE_TONEAREST, FE_UPWARD, FE_DOWNWARD, FE_TOWARDZERO};
    const struct { uint16_t bits; int flags; } cases[] = {
        {0x8000, FE_DIVBYZERO}, {0xfe00, 0},
        {0x0000, FE_DIVBYZERO}, {0xfc01, FE_INVALID}
    };
    int failed = 0;
    for (unsigned m = 0; m < sizeof modes / sizeof *modes; ++m) {
        if (fesetround(modes[m]) || fegetround() != modes[m]) return 2;
        for (unsigned i = 0; i < sizeof cases / sizeof *cases; ++i) {
            _Float16 x;
            memcpy(&x, &cases[i].bits, sizeof x);
            if (feclearexcept(FE_ALL_EXCEPT)) return 2;
            volatile _Float16 result = cr_rsqrtf16(x);
            int got = fetestexcept(FE_ALL_EXCEPT);
            (void)result;
            if (got != cases[i].flags) {
                printf("mode=%u bits=%04x flags=%d expected=%d\n",
                       m, (unsigned)cases[i].bits, got, cases[i].flags);
                failed = 1;
            }
        }
    }
    return failed;
}
```

The mode index follows the order in `modes`. The expected output at the
pinned revision is two lines per mode, one each for `8000` and `fe00`.

## Proposed change and observable differences

Use division to produce negative infinity at negative zero. Handle
negative NaNs before the domain check, using `x + x` to quiet a signaling
NaN and propagate a quiet one.

Two other effects matter when reviewing this change.

* With `CORE_MATH_SUPPORT_ERRNO` enabled, line 591 sets `EDOM` for all
  1,023 negative NaNs. The patch leaves the caller’s `errno` unchanged
  for these inputs. The test initialized it to `EAGAIN`.
* NaN sign and payload bits can change. For example, on the tested
  `-mfma` build, input `0xfe00` returned `0x7e01` before the change
  and `0xfe00` afterward. Input `0xfc01` changed from `0x7e01` to
  `0xfe01` and still raised invalid.

```diff
--- a/src/binary16/rsqrt/rsqrtf16.c
+++ b/src/binary16/rsqrt/rsqrtf16.c
@@ -585,13 +585,13 @@
   uint16_t i1 = u >> 10;
   uint16_t i2 = u & 0x3ff;
   static const b16u16_u nan = {.u = 0x7c01};
-  static const b16u16_u minus_inf = {.u = 0xfc00};
   if (u >> 15) { // case -0 or x < 0
+    if (u > 0xfc00) return x + x; // quiet -sNaN, propagate -qNaN silently
 #ifdef CORE_MATH_SUPPORT_ERRNO
     errno = (x != 0) ? EDOM : ERANGE;
 #endif
-    // x + nan.f raises invalid if x = -sNaN
-    return (u == 0x8000) ? minus_inf.f : x + nan.f;
+    // -0 raises divide-by-zero. Other negative inputs raise invalid.
+    return (u == 0x8000) ? 1.0f16 / x : x + nan.f;
   }
   if ((u >> 10) == 0x1f) return 1.0f16 / x; // NaN or Inf
   if (i1 == 0) { // subnormal case
```

## Verification

For each build and rounding mode, the MPFR comparison covered all
65,536 input encodings. The reference preserves the negative sign at
negative zero and keeps the division-by-zero flag from `mpfr_rec_sqrt`.
The proposed patch reduced the flag discrepancy count from 513 to zero.
The value discrepancy count stayed at zero.

A separate C check repeated the sweep with `CORE_MATH_SUPPORT_ERRNO`
both enabled and disabled. For positive finite inputs it compared
`x * y * y` with 1 at the boundaries of the rounding interval. Even a
midpoint needs at most 12 significant bits, so the product needs at most
35 and fits exactly in binary64. It checked exactness from the input
alone, since only powers of four have a dyadic reciprocal square root.
It tested special inputs separately. Deliberately changing one result,
dropping division by zero at negative zero, and raising invalid on
negative quiet NaNs each failed the corresponding check in all four modes.
