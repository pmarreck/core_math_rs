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
