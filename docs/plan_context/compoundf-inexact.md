# A missing inexact flag in binary32 compoundf

With `x = 0x1.8p-53f` and `y = 0x1p+36f`,
[`cr_compoundf` at CORE-MATH 441f0ee7](https://gitlab.inria.fr/core-math/core-math/-/blob/441f0ee772d5643ff21b223ebdaf320505302694/src/binary32/compound/compoundf.c#L527)
returns the correct binary32 value in all four modes on x86-64 Linux
with GCC 16.2.0. With `CORE_MATH_CHECK_INEXACT` enabled and flags
initially clear, downward and toward-zero rounding leave `FE_INEXACT`
clear. Both should set it.

| Rounding mode | C and MPFR result bits | C inexact | MPFR inexact |
| --- | --- | --- | --- |
| Nearest, ties to even | `3f800060` | yes | yes |
| Upward | `3f800061` | yes | yes |
| Downward | `3f800060` | no | yes |
| Toward zero | `3f800060` | no | yes |

## Why the flag matters

Here `x = 3 / 2^54`. The exact result is
`(2^54 + 3)^(2^36) / 2^(54 × 2^36)`. The numerator is odd, so no
factor of two cancels. Its bit length far exceeds the 24 significant
bits available in binary32. Every rounding mode must signal inexact.

The binary64 spacing immediately above one is `2^-52`. Adding
`3 × 2^-54` to one rounds to one in the two affected modes.
The guard in `is_exact_or_midpoint` excludes `x = 2^-53` but admits
this slightly larger input. The rounded sum looks like an exact power
of two with exponent zero. The helper returns true with `midpoint`
clear, so the caller [restores the saved flags](https://gitlab.inria.fr/core-math/core-math/-/blob/441f0ee772d5643ff21b223ebdaf320505302694/src/binary32/compound/compoundf.c#L1136)
after the fast path succeeds.

As a diagnostic, inserting `if (vd.f == 1.0) return 0;` immediately
after the helper computes `vd` restored inexact for this pair without
changing the four values. This experiment covers one input.

## Reproduction

Save the following as `example.c` in a fresh directory. The lines of
output follow the table order. The last column reports whether any
other exception was raised. It was zero in all four modes.

```c
#include <fenv.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

extern float cr_compoundf(float, float);

int main(void) {
    const int modes[] = {FE_TONEAREST, FE_UPWARD, FE_DOWNWARD, FE_TOWARDZERO};
    float x = 0x1.8p-53f, y = 0x1p+36f;
    for (int i = 0; i < 4; ++i) {
        if (fesetround(modes[i]) || feclearexcept(FE_ALL_EXCEPT)) return 1;
        float z = cr_compoundf(x, y);
        int flags = fetestexcept(FE_ALL_EXCEPT);
        uint32_t bits;
        memcpy(&bits, &z, sizeof bits);
        printf("%08x inexact=%d other=%d\n", (unsigned)bits,
               !!(flags & FE_INEXACT), !!(flags & ~FE_INEXACT));
    }
}
```

In this repository's `nix develop` shell, set `repo` to the repository
root and run these commands from the directory containing `example.c`.
The shell sets `CORE_MATH_SRC` to the pinned source.

```sh
src="$CORE_MATH_SRC/src/binary32/compound"
cc -O2 -frounding-math -fno-fast-math -ffp-contract=off -mfma \
   -DCORE_MATH_CHECK_INEXACT -I"$src" example.c "$src/compoundf.c" -lm -o example
./example

cc -O2 -DBIVARIATE_compoundf "$repo/tests/mpfr/bivariate32.c" \
   -lmpfr -lgmp -o mpfr-check
echo '25400000 51800000' | ./mpfr-check
```

The [MPFR comparison program](../../tests/mpfr/bivariate32.c) forms
`1 + x` exactly at 320 bits and rounds the power to binary32. After
the two input words, each result word is followed by a decimal flag
mask. Only inexact is set, giving 16 in every mode.

```text
25400000 51800000 3f800060 16 3f800061 16 3f800060 16 3f800060 16
```
