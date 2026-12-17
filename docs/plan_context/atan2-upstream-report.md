# Report to CORE-MATH: atan2 give-ups

Status: sent to core-math@inria.fr on 2026-12-08 at 12:45 EST; every claim rechecked against the C on 2026-12-09 (all 25 inputs exit at -O0, -O2 and -O2 -mfma; the class of each, printed by an instrumented tint_tod, is the one given; the typo is in exactly the five files named), no correction needed, with no
rejection this time. The first report of the 25 inputs (2026-12-07) had been
rejected by the list, which takes posts only from subscribers; the owner
subscribed his address and approved reports to the list (standing approval,
2026-12-08). This message combines the original report with the
round-to-nearest observation and the "exp_dRESS" typo that NOTICE reproduces
from upstream's `dint.h`.

To: core-math@inria.fr
Subject: atan2: "Unexpected worst-case found" exit on 25 inputs from atan2.wc

---

Hello,

At master 2a0cf1c8 (and at 4531625f), cr_atan2 prints "Unexpected worst-case found, please report to core-math@inria.fr" and exits with status 1 on 25 inputs, all of them listed in src/binary64/atan2/atan2.wc. The exit is the one in tint_tod (src/binary64/atan2/tint.h:414). The first input is

    cr_atan2(0x1.8000000000003p-51, 0x1.0000000000003p+0)   (atan2.wc line 28154)

To reproduce, from the repository root (GCC 16.2.0 on x86_64 Linux; the same result with -O0, -O2 and -O2 -mfma, all with -ffp-contract=off):

    cat > t.c <<'END'
    #include <stdio.h>
    double cr_atan2(double, double);
    int main(void) { printf("%a\n", cr_atan2(0x1.8000000000003p-51, 0x1.0000000000003p+0)); return 0; }
    END
    cc -O2 -ffp-contract=off -o t t.c src/binary64/atan2/atan2.c -lm && ./t

One observation that may help. In tint_tod (tint.h lines 409-415), the give-up covers four cases of the low 11 bits of a.h after the 53 significant bits. These inputs split as follows:

- low == 0x000 with a.m == 0, just above a double: 15 inputs
- low == 0x7ff with a.m == ~0, just below the next double: 3 inputs
- low == 0x400 with a.m == 0, just above a midpoint: 5 inputs
- low == 0x3ff with a.m == ~0, just below a midpoint: 2 inputs

In the first two cases every value within the error bound rounds to the same double to nearest, so those 18 inputs are decided in that mode; only the 7 midpoint cases need more precision there. The directed modes still need all 25.

All 25 inputs, as y,x, with their case and their line in atan2.wc:

    0x1.8000000000003p-51,0x1.0000000000003p+0   0x3ff  line 28154
    0x1.7fffffffffffdp-51,0x1.ffffffffffffap-1   0x400  line 28156
    0x1.dffffffffffe2p-49,0x1.3ffffffffffe2p-1   0x000  line 29190
    0x1.4ffffffffffebp-48,0x1.bffffffffffd6p-1   0x000  line 29199
    0x1.e00000000000fp-50,0x1.400000000000fp-1   0x7ff  line 29201
    0x1.dffffffffffb5p-47,0x1.fffffffffff88p-1   0x400  line 29204
    0x1.e00000000001ep-49,0x1.400000000001ep-1   0x000  line 29210
    0x1.b00000000001bp-49,0x1.200000000001bp-1   0x000  line 29211
    0x1.800000000000cp-50,0x1.000000000000cp-1   0x7ff  line 29213
    0x1.2000000000012p-48,0x1.8000000000024p-1   0x000  line 29219
    0x1.8000000000006p-51,0x1.0000000000006p-1   0x000  line 29223
    0x1.7fffffffffff4p-49,0x1.fffffffffffe8p-1   0x000  line 29224
    0x1.2000000000009p-49,0x1.8000000000012p-1   0x7ff  line 29226
    0x1.1fffffffffff7p-49,0x1.7ffffffffffeep-1   0x000  line 29231
    0x1.affffffffffe5p-49,0x1.1ffffffffffe5p-1   0x000  line 29234
    0x1.7fffffffffffap-50,0x1.ffffffffffff4p-1   0x000  line 29236
    0x1.1ffffffffffeep-48,0x1.7ffffffffffdcp-1   0x000  line 29238
    0x1.7ffffffffffe8p-48,0x1.fffffffffffdp-1    0x000  line 29241
    0x1.1ffffffffffe5p-47,0x1.fffffffffffb8p-1   0x400  line 29252
    0x1.dfffffffffff1p-50,0x1.3fffffffffff1p-1   0x000  line 29257
    0x1.5000000000015p-48,0x1.c00000000002ap-1   0x000  line 29263
    0x1.200000000001bp-48,0x1.0000000000024p-1   0x400  line 29281
    0x1.8000000000003p-52,0x1.0000000000003p-1   0x3ff  line 29285
    0x1.8000000000018p-49,0x1.0000000000018p-1   0x000  line 29286
    0x1.e00000000004bp-48,0x1.000000000003cp-1   0x400  line 29302

We found them while translating CORE-MATH to Rust and comparing the translation with the C code on its worst-case files. The classification comes from that translation of atan2.c and tint.h, which matches cr_atan2 bit for bit on atan2.wc, the special values and 12 million random inputs, with and without a hardware FMA.

Separately, a small typo: the permission notice in src/binary64/log/dint.h, log10/dint.h, log1p/dint.h, log10p1/dint.h and log2p1/dint_log2p1.h reads "exp_dRESS" where the MIT text has "EXPRESS".

Thank you for CORE-MATH.

## Resolution (upstream, 2026-12-09)

CORE-MATH fixed it in 952308d4, bec15d27 and 9a5cb004 ("[atan2] fixed issue
with exceptional cases", "reduce number of special checks", "for all
exceptions, y/x yields the correct rounding"): `tint_tod` now calls
`exceptions (y, x)` (tint.h) before its report and exit, which returns y/x
for 76 pairs and for the pairs with the same significands and both exponents
shifted alike, either sign. The typo was fixed in 6df0cd74. The port took both
with the pin move to b438e5e4: all 25 reported pairs are in upstream's
families, and y/x to nearest equals MPFR's correctly rounded atan2 on each,
with y positive and negated (src/atan2/known.rs is now that test). In the
directed modes y/x, rounded in the mode, is atan2's correct rounding too (the
same test, with the port's `atan2_with` in each mode: MPFR agrees on all 50
pairs and, below, on the 87,572 inputs of the families).

## Upstream's exceptions checked against MPFR (2026-12-10)

Paul Zimmermann's reply (2026-12-09) said the fix hard-codes the results for
(y, x), (-y, x) and (2^e y, 2^e x), and that he was not sure it works when
2^e y is subnormal. A check of the C itself (.evidence/atan2-exceptions/check.c,
not tracked: cr_atan2 at b438e5e4 under fesetround against mpfr_atan2 with
mpfr_subnormalize, built as the oracle is) took the 76 entries with the four
sign combinations, scaled by 2^k for every k that keeps both operands normal,
and the 328 exact scalings with a subnormal y: 608,180 inputs, 2,432,720
results in the four modes. Built with its exit made to return, 2a0cf1c8 gives
up on 960,218 of them. At b438e5e4:

- every result the C returns is MPFR's, in all four modes (y/x is correctly
  rounded in the directed modes too, not only to nearest);
- no input with x < 0 reaches the give-up, in either revision, so the match,
  which ignores signs, never returns y/x where atan2 is near +-pi;
- the C still gives up on 524 results, 164 inputs, all with a subnormal y:
  its match compares encodings, and a subnormal y no longer has its entry's
  significand field. The first is cr_atan2(0x0.efffffffffff1p-1022,
  0x1.3ffffffffffe2p-975); 32 of the results are to nearest.

Scaling such a pair by 2^64 before the match (exact; the quotient is
unchanged) removes all 524: with that change every one of the 2,432,720
results is MPFR's and nothing gives up. A reply to Paul with the change and
these numbers is drafted (.evidence/atan2-exceptions/reply-to-paul.txt) for
the owner. The port, which follows the C, gives up on the same 32 inputs to
nearest (RoundingUnproven, with MPFR's result as its closest);
known.rs's upstreams_exceptional_families_give_mpfrs_result holds it to that
on 87,572 of the inputs.

## Spurious underflow in the second stage (2026-12-13, not yet reported)

Found with the rounding modes and flags of atan2 (`atan2_status`, compared with
the C under `fesetround` of each mode). Not sent: the owner decides.

`cr_atan2` raises underflow, besides inexact, for a few inputs whose result is
a normal number, where IEEE 754 raises inexact only. Only the flags are wrong;
the results are the correctly rounded ones. The first input found, to nearest:

    cr_atan2(-0x1.80c546cceff09p-970, 0x1.8ac3a9d80d4e5p-918) = -0x1.f309d521b4281p-53
    flags: underflow inexact   (IEEE 754: inexact)

The operation is line 578 of atan2.c at the pin, in the second stage of the fast
path:

    double zl = rdh * (__builtin_fma(dh, -zh, nh) + (nl - (nh*rdh)*dl));

With `y` about 2^-970 and `x` about 2^-918 the residual `nh` is about 2^-1000 and
the error terms of the products fall below 2^-1022 and are not representable;
the fused multiply-add rounds them and raises underflow. The guard before it
(`if (x < 0x1p-920) { x *= 0x1p920; y *= 0x1p920; }`) looks at `x` only, while
the products involve `y` (about 2^-52 `x` when the second stage is reached
with `|x/y|` just under 2^53). The oracle's comparison counts them as
`c_wrong_flags` with `c_extra_underflow`: 3 of about 22.7 million inputs to nearest,
downward and toward zero and 4 upward, the other flags and every result
agreeing (`tests/oracle/deviations.txt`; an instrumented copy of the C
shows the flag raised at that line). MPFR
(`tests/mpfr/atan2.c`, the flags as IEEE 754 defines them) confirms the
port's flags on each of them.
