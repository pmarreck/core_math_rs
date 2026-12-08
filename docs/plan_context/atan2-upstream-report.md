# Draft report to CORE-MATH: atan2 give-ups in round-to-nearest

Status: draft, not sent. Sending it from the owner's account needs his
approval (PLAN). ExNative reported the 25 inputs on 2026-12-07; this adds one
observation.

---

To: core-math@inria.fr
Subject: atan2: 18 of the 25 reported worst cases are decided in round-to-nearest

Hello,

Following the report of 25 atan2.wc inputs on which cr_atan2 gives up
("Unexpected worst-case found"), here is one observation that may help.

In `tint_tod` (src/binary64/atan2/tint.h, lines 409-415 at 4531625f and
unchanged at 2a0cf1c8), the give-up covers four cases of the low 11 bits of
`a.h` after the 53 significant bits. For these inputs they split as follows:

- `low == 0x000` with `a.m == 0`, just above a double: 15 inputs
- `low == 0x7ff` with `a.m == ~0`, just below the next double: 3 inputs
- `low == 0x400` with `a.m == 0`, just above a midpoint: 5 inputs
- `low == 0x3ff` with `a.m == ~0`, just below a midpoint: 2 inputs

In the first two cases every value within the error bound rounds to the same
double to nearest, so the 18 inputs are decided in that mode. Only the 7
midpoint cases need more precision there. The directed modes still need all 25.

The classification comes from a Rust translation of atan2.c and tint.h that
matches cr_atan2 bit for bit on atan2.wc, the special values and 12 million
random inputs, with and without hardware FMA. The inputs, by case:

```
0x000 0x1.1ffffffffffeep-48,0x1.7ffffffffffdcp-1
0x000 0x1.1fffffffffff7p-49,0x1.7ffffffffffeep-1
0x000 0x1.2000000000012p-48,0x1.8000000000024p-1
0x000 0x1.4ffffffffffebp-48,0x1.bffffffffffd6p-1
0x000 0x1.5000000000015p-48,0x1.c00000000002ap-1
0x000 0x1.7ffffffffffe8p-48,0x1.fffffffffffdp-1
0x000 0x1.7fffffffffff4p-49,0x1.fffffffffffe8p-1
0x000 0x1.7fffffffffffap-50,0x1.ffffffffffff4p-1
0x000 0x1.8000000000006p-51,0x1.0000000000006p-1
0x000 0x1.8000000000018p-49,0x1.0000000000018p-1
0x000 0x1.affffffffffe5p-49,0x1.1ffffffffffe5p-1
0x000 0x1.b00000000001bp-49,0x1.200000000001bp-1
0x000 0x1.dffffffffffe2p-49,0x1.3ffffffffffe2p-1
0x000 0x1.dfffffffffff1p-50,0x1.3fffffffffff1p-1
0x000 0x1.e00000000001ep-49,0x1.400000000001ep-1
0x3ff 0x1.8000000000003p-51,0x1.0000000000003p+0
0x3ff 0x1.8000000000003p-52,0x1.0000000000003p-1
0x400 0x1.1ffffffffffe5p-47,0x1.fffffffffffb8p-1
0x400 0x1.200000000001bp-48,0x1.0000000000024p-1
0x400 0x1.7fffffffffffdp-51,0x1.ffffffffffffap-1
0x400 0x1.dffffffffffb5p-47,0x1.fffffffffff88p-1
0x400 0x1.e00000000004bp-48,0x1.000000000003cp-1
0x7ff 0x1.2000000000009p-49,0x1.8000000000012p-1
0x7ff 0x1.800000000000cp-50,0x1.000000000000cp-1
0x7ff 0x1.e00000000000fp-50,0x1.400000000000fp-1
```

Thank you for CORE-MATH.
