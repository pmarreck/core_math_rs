# A signed addition in the binary64 sinpi table lookup

In [CORE-MATH 441f0ee7](https://gitlab.inria.fr/core-math/core-math/-/blob/441f0ee772d5643ff21b223ebdaf320505302694/src/binary64/sinpi/sinpi.c#L299),
`cr_sinpi(0x1.000007fffffffp+41)` passes `INT_MAX` to `sincosn` on
x86-64 Linux with GCC 16.2.0. The helper adds 1024 to that signed
integer to determine the cosine sign. The sum exceeds the range of
a 32-bit `int`. The caller uses only the sine. We observed no incorrect
sine value or exception flag.

## Following one input

The binary64 encoding is `0x428000007fffffff`. In the large-argument
branch of `cr_sinpi` the biased exponent is 1064. The initial shift
of −1 becomes zero, leaving the significand unchanged. Its low 11 bits
are nonzero, so execution reaches the call on line 182.

The low 32 bits of the significand are `0x7fffffff`. A trace inside
`sincosn` confirmed that the conversion to its `int s` parameter gave
2147483647 on this build. To check the sum without overflowing, insert
the following observation before the first `int sc` in `sinpi.c`, include
`<stdio.h>`, and call `cr_sinpi` with the hexadecimal literal above.

```c
fprintf(stderr, "s=%d, widened sum=%lld\n", s, (long long)s + 1024);
```

The widened sum is 2147484671. Only bit 11 of the sum matters. Casting
before addition keeps the low bits and lets the operation wrap in
unsigned arithmetic, as in the corresponding helper in
[cospi.c](https://gitlab.inria.fr/core-math/core-math/-/blob/441f0ee772d5643ff21b223ebdaf320505302694/src/binary64/cospi/cospi.c).

```diff
-  int sc = ((s+1024)>>11)&1;
+  int sc = (((uint32_t)s+1024)>>11)&1;
```

## Why check the sign directly?

We checked both signs of every magnitude from `0x428000007ffff000`
through `0x428000007fffffff` in each of the four rounding modes.
Four exact integers bypassed the helper. Of the remaining 8,188 inputs,
1,024 produced a widened sum above `INT_MAX` in each mode.

At both `-O0` and `-O2`, the original C and a copy with unsigned addition
in both helpers agreed with MPFR on all 8,192 sine results and flag sets
per mode. Both builds used `-ffp-contract=off -fno-fast-math
-frounding-math -mfma`.

As a control, changing the unsigned offset from 1024 to 1023 moved the
cosine sign transition by one tick. The direct sign comparison caught
four errors per mode, at both signs of `0x428000007ffff400` and
`0x428000007ffffc00`. Every returned sine still matched MPFR.
This branch returns only `sh + sl`, so a check of that sum alone misses
the change. The sample exercises `sincosn` only. It leaves reachability
of the same expression in `sincosn2` open.
