# Report to CORE-MATH: cr_pow, one wrong result and four wrong flags

Status: sent to core-math@inria.fr on 2026-12-09 03:56 EST from the owner's address (standing approval), as below, with two wording fixes made before sending: the upward result is "the least double that is not below the value", and the -O0 remark no longer points at the -O2 output. Corrections and proofs of its reasoned statements followed at 08:30 EST (last section): sections 4 and 5 had imprecise causes, section 4 counted rows rather than distinct inputs, and the two "argued" remarks of section 1 are withdrawn.

To: core-math@inria.fr
Subject: pow: (-2^-1024)^-1 is wrong in two rounding modes; the exception flags differ from IEEE 754 in four ways

---

Hello,

At master 2a0cf1c8 (and at 4531625f), cr_pow differs from the correctly rounded
result and from IEEE 754's exception flags on a few inputs, when called under
fesetround and with the flags read back. We found them translating cr_pow to
Rust with all four rounding modes and comparing, on 24,990,801 inputs per mode
(the 1,003,653 of pow.wc, 11,987,148 special values and 12,000,000 random
ones), with MPFR as the judge: for each input where the translation and the C
differ, MPFR (mpfr_pow, then mpfr_subnormalize, tininess after rounding, no
underflow for an exact result: the mapping of support/check_worst_uni.c) agrees
with the translation and not with the C. There is no other difference. In
round-to-nearest every result is correct; only flags deviate there.

Everything below is for GCC 16.2.0 on x86_64 Linux, `-O2 -ffp-contract=off
-frounding-math` (the same with `-mfma`). To reproduce, from the repository root:

    cc -O2 -ffp-contract=off -frounding-math -Isrc/binary64/pow \
       -o repro repro.c src/binary64/pow/pow.c -lm && ./repro

where repro.c is at the end of this message. Its output is:

    pow(-0x1p-1024, -1)                upward     result=-inf flags=overflow inexact | IEEE 754: -0x1.fffffffffffffp+1023, overflow inexact
    pow(-0x1p-1024, -1)                downward   result=-0x1.fffffffffffffp+1023 flags=overflow inexact | IEEE 754: -inf, overflow inexact
    pow(0x1.8p+31, 33)                 nearest    result=inf flags=none | IEEE 754: inf, overflow inexact
    pow(0x1p-1074, 0x1p+1014)          nearest    result=0x0p+0 flags=overflow underflow inexact | IEEE 754: 0, underflow inexact
    pow(2, -1022.5)                    nearest    result=0x0.b504f333f9de6p-1022 flags=underflow | IEEE 754: 0x0.b504f333f9de6p-1022, underflow inexact
    pow(2, -0x1.0cap+10)               nearest    result=0x0.0000000000001p-1022 flags=underflow | IEEE 754: 0x0.0000000000001p-1022, underflow inexact
    pow(0x1.0000000000001p+945, -1)    upward     result=0x1.fffffffffffffp-946 flags=underflow inexact | IEEE 754: 0x1.fffffffffffffp-946 (normal), inexact
    pow(0x1.0000000000001p+945, -1)    nearest    result=0x1.ffffffffffffep-946 flags=inexact | IEEE 754: normal, inexact

## 1. A wrong result: (-2^-1024)^-1 in upward and downward

The result is -2^1024, which overflows. Upward the correct result is -DBL_MAX
(the least double that is not below the value) and downward -inf;
cr_pow returns -inf upward and -DBL_MAX downward, the two swapped. Nearest and
toward zero are right. MPFR: upward -0x1.fffffffffffffp+1023, downward -inf,
overflow and inexact in both.

Cause (proven by the patch below): pow.c line 1253, in the overflow branch of
exact_pow:

    *r = _s * (0x1p1023 + 0x1p1023);

The sum is rounded in the current mode (+inf to nearest and upward, DBL_MAX
downward and toward zero) and only then takes the sign. A negative result
needs the sum of the two negative values, or `_s * 0x1p1023 + _s * 0x1p1023`.
It is reached for exactly one input: x negative power of two with y an odd
integer and x^y = -2^1024 (a larger result is settled by the first phase), that
is x = -2^-1024, y = -1. The same sign-blind form is at line 1944
(`return 0x1p1023 + 0x1p1023`, and `0x1p-1074 * 0.5`, in the last phase, for
qR.ex >= 10), and in pow.h qint_tod for a.ex < -1074 (a product of two least
subnormals); we could not reach either with a negative result (the first phase
settles such results, and a negative result needs an odd integer y), so this
part is argued, not demonstrated.

## 2. Overflow and inexact missing: (3 * 2^30)^33 and the like

    pow(0x1.8p+31, 33)  nearest: inf, no flag      IEEE 754: overflow, inexact
    pow(0x1.8p+32, 32), pow(0x1.4p+49, 21), pow(0x1.4p+129, 8), ... the same

16 inputs per mode, all with x = m*2^e, y an integer in 2..33 and m^y fitting 53
bits. The C returns the right infinity or largest double and raises nothing.

Cause (proven by the patch below): is_exact, pow.c line 1418,

    t = 64 - __builtin_clzll (m);

takes the bit count of m where the comment above it ("2^(t-1) <= m^y < 2^t")
and the preceding loop, which computes `my = m^y` and never uses it, mean the
bit count of my. For m = 3 and y = 33, t is 2 instead of 53, ez = 990 + 2 stays
below 1024, and is_exact says the power is exact, although 3^33 * 2^990
overflows. The result of the first phase is then returned with the flags
restored (`if (exact) set_flag (flag)`, line 1782), so the caller sees none.

## 3. A spurious overflow: a subnormal power of two to a huge power

    pow(0x1p-1074, 0x1p+1014)  nearest: 0, overflow underflow inexact
                               IEEE 754: 0, underflow inexact

1,748 inputs per mode: x = +-2^e (2^-1074, 2^-991, 2^-975, ...), y a huge
integer (above 2^1000 up to DBL_MAX) with |y * e| beyond DBL_MAX. The result is
0 or the least subnormal, never an overflow.

Cause (proven by the patch below): is_exact, pow.c line 1405,

    return -1074 <= y * e && y * e < 1024;

computes the double product y * e, which overflows (and raises overflow and
inexact) when |y * e| exceeds DBL_MAX, whatever the result is. For m = 1 an
integer y of 1075 or more cannot give an exact result (|e| >= 1 and then
|y * e| >= 1075), so `return y <= 1074 && ...` avoids the product.

## 4. Underflow without inexact: a subnormal result of the second or last phase

    pow(2, -1022.5)       nearest: 0x0.b504f333f9de6p-1022, underflow
                          IEEE 754: the same value, underflow inexact
    pow(2, -0x1.0cap+10)  nearest: 0x0.0000000000001p-1022, underflow

110 such inputs per mode (x = 2 or 1/2 and y a short fraction). Cause (proven by
the patch below): the conversions of the second and the last phase to a
subnormal (dint_tod_subnormal, dint_tod and qint_tod;
pow.h lines 297, 348, 442 and 495) raise only `feraiseexcept (FE_UNDERFLOW)`. The inexact flag is then the one the first
phase left (its floating-point operations raise it, and it is restored when
is_exact says so); when the first phase is exact (x a small power of two and y
a short fraction, so that its logarithm and product are exact) and GCC removes
the operations whose results the deferred exponential does not use, inexact is
never raised. The deviation depends on the compiler: at -O0, where the
operations are kept, the C raises underflow and inexact.
Raising `FE_UNDERFLOW | FE_INEXACT` at those four lines fixes it, since a value
that reaches them is not exact.

## 5. Underflow raised for a normal result, in the directed modes

    pow(0x1.0000000000001p+945, -1), upward: 0x1.fffffffffffffp-946, underflow inexact
                                     IEEE 754: inexact (the result is normal)
    pow(0x1.ffffffffffffep-271, 3.5), toward zero: the same kind

8 inputs upward, 14 downward and 47 toward zero (none to nearest) in our set, all
with results near 2^-945. Cause (argued, then confirmed on the whole set by the
patch below): in the first phase the low part of the exponential, scaled by a
power of two, falls below 2^-1022 and is inexact (or the fma of the rounding
test cancels to a tiny inexact value) in a directed mode, and the hardware
raises underflow although the result is normal. The patch clears underflow
once exp_1 has returned a normal result (it returns NaN for the subnormal
range), if it was clear on entry.

## The patch, and its effect

The following changes, and no other, make cr_pow agree with MPFR on every one
of those inputs, in the four modes, results and flags (we ran the translation
against the patched C: no difference on 4 x 24,990,801 inputs):

    @@ -1250,7 +1250,7 @@
             g = -1075;
           }
           else if (1024 <= G) { // overflow
    -        *r = _s * (0x1p1023 + 0x1p1023);
    +        *r = _s * 0x1p1023 + _s * 0x1p1023;
             g = 1024;
           }
           else {
    @@ -1402,7 +1402,7 @@
         if (y == 0 || y == 1)
           return 1;
         if (m == 1)
    -      return -1074 <= y * e && y * e < 1024;
    +      return y <= 1074 && -1074 <= y * e && y * e < 1024;
         // now for y < 0 or 33 < y it cannot be exact
         if (y < 0 || 33 < y)
           return 0;
    @@ -1415,7 +1415,7 @@
         for (int i = 2; i < y_int; i++)
           my = my * m;
         // my = m^y
    -    t = 64 - __builtin_clzll (m);
    +    t = 64 - __builtin_clzll (my);
         // 2^(t-1) <= m^y < 2^t thus 2^(e*y + t - 1) <= |x^y| < 2^(e*y + t)
         int64_t ez = e * y_int + t;
         if (ez <= -1074 || 1024 < ez)
    @@ -1728,7 +1728,7 @@
     
       double lh, ll;
     
    -  FLAG_T flag = get_flag ();
    +  FLAG_T flag = get_flag (); int u0 = fetestexcept (FE_UNDERFLOW);
     
       // approximate log(x)
       int cancel = log_1 (&lh, &ll, x);
    @@ -1782,6 +1782,7 @@
       if (exact)
         // restore inexact flag
         set_flag (flag);
    +  if (!u0 && res_h == res_h && __builtin_fabs (res_h) >= 0x1p-1022) feclearexcept (FE_UNDERFLOW);
     
       if (__builtin_expect (res_min == res_max, 1)) {
         /* when res_min * ex is in the subnormal range, exp_1() returns NaN
    @@ -294,7 +294,7 @@
     
      end:
       if (underflow && !exact) {
    -    feraiseexcept (FE_UNDERFLOW); // raise underflow
    +    feraiseexcept (FE_UNDERFLOW | FE_INEXACT); // raise underflow
     #ifdef CORE_MATH_SUPPORT_ERRNO
         errno = ERANGE; // underflow
     #endif
    @@ -345,7 +345,7 @@
           e.u = ((a->ex + 1023) & 0x7ff) << 52;
       } else { // subnormal case
         if (!exact) {
    -      feraiseexcept (FE_UNDERFLOW); // raise underflow
    +      feraiseexcept (FE_UNDERFLOW | FE_INEXACT); // raise underflow
     #ifdef CORE_MATH_SUPPORT_ERRNO
           errno = ERANGE; // underflow
     #endif
    @@ -439,7 +439,7 @@
         // code adapted from dint_tod_subnormal()
         uint64_t ex = -(1011 + a->ex);
         // in all cases we have underflow
    -    feraiseexcept (FE_UNDERFLOW); // raise underflow
    +    feraiseexcept (FE_UNDERFLOW | FE_INEXACT); // raise underflow
     #ifdef CORE_MATH_SUPPORT_ERRNO
         errno = ERANGE; // underflow
     #endif
    @@ -492,7 +492,7 @@
         else
           e.u = ((a->ex + 1023) & 0x7ff) << 52;
       } else { // subnormal case
    -    feraiseexcept (FE_UNDERFLOW); // raise underflow
    +    feraiseexcept (FE_UNDERFLOW | FE_INEXACT); // raise underflow
     #ifdef CORE_MATH_SUPPORT_ERRNO
         errno = ERANGE; // underflow
     #endif

(The first five hunks are in pow.c and the last four in pow.h; the line
numbers are those of the files at 2a0cf1c8. We do not
claim these are the best fixes, only that they are sufficient.)

## The counts, for reference

Inputs among the 24,990,801 of each mode on which cr_pow is wrong (the pow.wc
file contains the inputs of section 1 twice, which is why it counts 2):

| | nearest | upward | downward | toward zero |
|---|---|---|---|---|
| wrong result (1) | 0 | 2 | 2 | 0 |
| overflow raised, not IEEE (3) | 1748 | 1748 | 1748 | 1748 |
| overflow, inexact missing (2) | 16 | 16 | 16 | 16 |
| inexact missing (2 and 4) | 126 | 126 | 126 | 126 |
| underflow raised, not IEEE (5) | 0 | 8 | 14 | 47 |
| inputs with a wrong flag | 1874 | 1882 | 1888 | 1921 |

## repro.c

```c
/* Reproducers for the deviations of cr_pow from IEEE 754, found by comparing a
   Rust translation of CORE-MATH with the C under every rounding mode. Build
   from the root of CORE-MATH (master 2a0cf1c8):

     cc -O2 -ffp-contract=off -frounding-math -Isrc/binary64/pow \
        -o repro repro.c src/binary64/pow/pow.c -lm && ./repro

   Each case calls cr_pow under fesetround of a mode, with the exception flags
   cleared first, and prints the result, the flags and what IEEE 754 requires
   (the correctly rounded result, from MPFR, and the flags it prescribes). */
#include <fenv.h>
#include <stdio.h>
#include <string.h>

double cr_pow(double, double);

static const char *flags_name(int e) {
  static char buf[64];
  buf[0] = 0;
  if (e & FE_INVALID) strcat(buf, "invalid ");
  if (e & FE_DIVBYZERO) strcat(buf, "divbyzero ");
  if (e & FE_OVERFLOW) strcat(buf, "overflow ");
  if (e & FE_UNDERFLOW) strcat(buf, "underflow ");
  if (e & FE_INEXACT) strcat(buf, "inexact ");
  if (!buf[0]) strcpy(buf, "none ");
  return buf;
}

static void run(const char *title, double x, double y, int mode, const char *mode_name,
                const char *ieee) {
  fesetround(mode);
  feclearexcept(FE_ALL_EXCEPT);
  volatile double r = cr_pow(x, y);
  int e = fetestexcept(FE_ALL_EXCEPT);
  fesetround(FE_TONEAREST);
  printf("%-34s %-10s result=%a flags=%s| IEEE 754: %s\n", title, mode_name, r, flags_name(e), ieee);
}

int main(void) {
  /* 1. A wrong result: (-2^-1024)^-1 = -2^1024 overflows; upward it is -DBL_MAX
        (the double nearest to it on the side of +inf), downward -inf. */
  run("pow(-0x1p-1024, -1)", -0x1p-1024, -1.0, FE_UPWARD, "upward", "-0x1.fffffffffffffp+1023, overflow inexact");
  run("pow(-0x1p-1024, -1)", -0x1p-1024, -1.0, FE_DOWNWARD, "downward", "-inf, overflow inexact");
  /* 2. Overflow and inexact missing: (3 * 2^30)^33 = 3^33 * 2^990 overflows. */
  run("pow(0x1.8p+31, 33)", 0x1.8p+31, 33.0, FE_TONEAREST, "nearest", "inf, overflow inexact");
  /* 3. A spurious overflow: the least subnormal to the power 2^1014 underflows. */
  run("pow(0x1p-1074, 0x1p+1014)", 0x1p-1074, 0x1p+1014, FE_TONEAREST, "nearest", "0, underflow inexact");
  /* 4. Underflow without inexact: 2^-1022.5 is a subnormal, not a double. */
  run("pow(2, -1022.5)", 2.0, -1022.5, FE_TONEAREST, "nearest", "0x0.b504f333f9de6p-1022, underflow inexact");
  run("pow(2, -0x1.0cap+10)", 2.0, -0x1.0cap+10, FE_TONEAREST, "nearest", "0x0.0000000000001p-1022, underflow inexact");
  /* 5. A spurious underflow in a directed mode: the result is about 2^-945. */
  run("pow(0x1.0000000000001p+945, -1)", 0x1.0000000000001p+945, -1.0, FE_UPWARD, "upward", "0x1.fffffffffffffp-946 (normal), inexact");
  run("pow(0x1.0000000000001p+945, -1)", 0x1.0000000000001p+945, -1.0, FE_TONEAREST, "nearest", "normal, inexact");
  return 0;
}
```

## Follow-up: corrections and proofs (sent 2026-12-09 08:30 EST)

Sent to the same thread after the owner asked that every claim in a public report be proven, not argued. Each statement below was checked against the C at 2a0cf1c8 (GCC 16.2.0; -O2 and -O0, with and without -mfma) with a tracer that unmasks one exception in MXCSR, records each faulting instruction, single-steps it and maps it to its source line, and with instrumented copies of pow.c built in a Nix derivation from the pinned source. The body as sent:

```text
Hello,

A follow-up to this morning's pow report. A few of its statements were
reasoned rather than shown. We have now checked each of them against the C at
2a0cf1c8 (GCC 16.2.0, x86_64 Linux, the flags of the report, at -O2 and -O0,
with and without -mfma). Three need correcting and two remarks are withdrawn.
The deviations, the reproducer and the patch are unchanged.

To find which instruction raises a flag, we unmasked that one exception in
MXCSR (the x87 stays masked), recorded the address of each instruction that
faulted, let it complete by masking the exception and single-stepping it, and
mapped the addresses to source lines with addr2line.

Corrections

1. Section 4, the cause. We wrote that the first phase is exact for these
inputs and that GCC removes the operations the deferred exponential does not
use. In fact the logarithm and the high part of y * log(x) are exact, but the
low part is not: at -O0 the inexact flag comes from the fma that computes it in
s_mul (pow.h line 158; without -mfma, from inside the C library's fma). At
-O2, GCC moves that fma (and, without -mfma, a_mul's at line 149) after the
range tests of exp_1 (pow.c lines 969 and 996). On the path where exp_1 returns
NaN and defers to the second phase (rh < RHO1) it is therefore never executed,
and no instruction of the call raises inexact. On every input of this class,
in the four modes, the C raises underflow alone at -O2 and underflow and
inexact at -O0, with and without -mfma.

2. Section 4 and the table, the counts. Section 4 has 106 distinct inputs per
mode, not 110: four of them occur twice in our input set. In the table,
"inexact missing (2 and 4)" is 122 distinct inputs per mode (the 126 we gave
counts rows of our set), and "inputs with a wrong flag" is 1870, 1878, 1884
and 1917 (nearest, upward, downward, toward zero).

3. Section 5, the cause. Of the two causes we offered, only the first occurs.
In all 69 inputs (8 upward, 14 downward, 47 toward zero), at -O2 and -O0, with
and without -mfma, the one instruction that raises underflow is the scaling of
the low part at the end of exp_1, `*el *= _d.f` (pow.c line 1056). The fma of
the rounding test never does. The results lie between 2^-946 and 2^-935, all
normal.

Withdrawn

4. The two remarks of section 1 marked "argued, not demonstrated":

- Line 1944 never returns for a negative result. A negative result needs y an
  odd integer, so 1 <= |y| < 2^53 and the first phase computes rh (the test at
  line 1744 does not replace it with NaN). For |y log|x|| >= 1024, rh is above
  RHO3 or below RHO0, so exp_1 (lines 971 and 997) settles the overflow or the
  underflow and the first phase returns at line 1793, before the last phase.
  With the branch at line 1938 instrumented, 2,813,776 calls (x negative, for
  every exponent and 8 significands; y an integer of either parity with
  |y log2|x|| from 1400 to 1600; the four modes) never reach it.

- The branch of qint_tod for a->ex < -1074 (pow.h line 499): called directly
  with -2^-1076, which is outside the range stated in subnormalize_qint
  (12 <= ex < 64), it returned correctly signed results in all four modes, and
  we know of no input of cr_pow that reaches it. We have no evidence of a
  defect there.

Shown since

5. Section 1: pow(-2^-1024, -1) is the only input that takes the overflow
branch of exact_pow (line 1253) with a negative sign. For x = -2^E that branch
needs G = E*y >= 1024, and a negative result needs y odd. For G >= 1025,
y log|x| >= 1025 log 2 > RHO3, so the first phase returns at line 1793, before
exact_pow (line 1909). For G = 1024 with y odd, y = 1 would need E = 1024, so
y = -1 and E = -1024. With line 1253 instrumented, every x = -2^E (E from -1074
to 1023) with every odd y within 6 of 1024/E, in the four modes (58,636 calls),
reaches it for that input only.

6. Section 3, why the first is_exact hunk is safe for every input: is_exact
returns before the m == 1 test when |x| = 1 (line 1377), and that test is
inside `if (y >= 0 && is_int (y))` (line 1385). There |e| >= 1 and y >= 0, so
y >= 1075 gives |y*e| >= 1075, which is never exact.

7. The descriptions of sections 2, 3 and 5 hold for every input of our set.
Section 2: x = m*2^e with y an integer in 2..33 and m^y < 2^53, and the C's
result is MPFR's (only the flags differ). Section 3: x = +-2^e and y an
integer >= 2^1000 with |y*e| > DBL_MAX, and the result is +-0 or +-2^-1074.
Section 5: the C's result is MPFR's.

We can send the tracing harness and the instrumented builds if they are useful.

Thank you, and sorry for the imprecision.
```

## Resolution (upstream, 2026-12-09)

CORE-MATH applied the proposed patch in a97226ee ("[pow] fixed issues reported
by Peter Marreck"), hunk for hunk, with x86 intrinsics for the underflow flag
(`test_underflow`, `clear_underflow`), and added the reproducers to pow.wc
under "# issues reported by Peter Marreck". The port moved its pin to b438e5e4:
tests/oracle/deviations.txt records no deviation, no row of
tests/support/pow_status.txt is listed as differing, and the port's is_exact
has the two fixes as well.
