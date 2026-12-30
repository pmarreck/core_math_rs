# tgamma and lgamma

Every statement here is backed by a check that was run (named in the
statement) or is marked "argued, not shown".

## tgamma

`tgamma`, `tgamma_with::<R>` (the four rounding modes) and
`tgamma_status::<R>`, a translation of CORE-MATH's `cr_tgamma`.

### Comparison with the C (shown by the oracle)

The oracle compared the port with the C run under `fesetround` of each mode,
and the status with the C's flags, on 13,047,215 distinct inputs (13,087,166
rows: the 545,538 lines of `tgamma.wc`, the special values, the integers and
half-integers with their neighbors, the arguments of the C's table of
exceptions, and 12 million random arguments of three kinds). Result: 0
mismatches in nearest, upward, downward and toward zero, and in the flags of
each. The digests of the rounding comparison (nearest, upward, downward, toward
zero) are 7296efc300a561ca, 3eb00112091bda81, 3ea554f6055e6858 and
fb8e155a74222043, the same with the FMA instruction and with `libm::fma`.
The C's flags and the port's both equal the hand-written table
`tests/support/tgamma_status.txt` (52 rows, four modes).

An independent check with MPFR (a scratch program, not committed: `mpfr_gamma`
rounded to binary64 with subnormals in each mode) agreed with the port on
1,106,616 rows (random arguments in [-190, 175] and in [-6, 6], random
exponents, the integers and half-integers with neighbors, and 600 doubles
around the overflow threshold; rows, not distinct inputs) in all four modes.

### The C cannot give up

Neither `cr_tgamma` nor `cr_lgamma` calls `exit` or prints (a grep of both
sources); their tables of exceptions return the approximation when the argument
is not in the table. So neither has a `try_` form.

### How the modes are done here

- The fast paths run in round-to-nearest in every mode and decide their
  rounding test with `decide` of `src/modefloat.rs`, with `|eps|`: the C's own test
  in round-to-nearest (`round_pair_scaled`, as the C writes it) and the shared `rounding::decide`
  in a directed mode (its lemmas, `src/rounding/decide.rs`: exact for any `fh`, `fl` and `eps`).
- The accurate path does every `+`, `-`, `*`, `/` and fused multiply-add in the
  mode through `F<R>` (`src/modefloat.rs`). The C's mode probe
  (`crr`) is translated with `F<R>` like the rest; a control that replaces it
  with zero makes the downward comparison fail (control
  `tgamma-accurate-mode-probe-dropped`, which failed as it should).
- The accurate path ran for 641 of 4,000,000 random arguments in [-20, 20]
  (one instrumented run, round-to-nearest), 25,241 of 4,000,000 in [-0.25,
  0.25], 46 of 4,000,000 in [0.25, 4].
- `F<R>` is operator syntax and nothing more: its `+`, `-`, `*`, `/` and fused
  multiply-add are `round_sum`, `round_product`, `round_div` and `round_fma` of
  `src/rounding.rs`, which are exact for every operand
  (`round_sum` and `round_product` by the SMT lemmas `tests/proofs/round_sum_*.smt2` and
  `round_product_*.smt2`; `round_fma` by its integer path, `exact_fma`, for a product below
  2^-969 or an addend that does not align, with its own proofs and tests; `round_div` by its
  integer division, tested against a reference that shares none of its code: no SMT lemma). The port's own arithmetic
  for those operands (an integer product below 2^-969, `tiny_fused` with its
  round-to-nearest fallback, and a division that required a dividend and quotient
  of at least 2^-969) is gone, and with it the two open points the port reported.
  `src/modefloat/tests.rs` checks the operators against the helpers in every
  range, including tiny operands, with cases the former fallback got wrong.
- The double-double helpers `fasttwosum`, `fastsum`, `muldd` and `polydd` are those
  of `src/rounding/dd.rs` with the operands unwrapped; the helpers specific to the
  gamma functions (`sumdd`, `twosum`, `muldd3`, `mulddd`, `polyddd`, `polydddfst`)
  are written over `F<R>`.

### Flags

- `tgamma(n)` for a positive integer `n` raises nothing up to `n = 23` and
  inexact from 24: the C's flags on the table rows `twenty-three` and
  `twenty-four` (shown: the C compared with the table).
- Overflow from `x = 0x1.573fae561f648p+7` in every mode: a scratch MPFR program
  gives gamma at that double above 2^1024 (by a relative 9.8e-14) and gamma at
  the double below it under the largest double (below 2^1024 by a relative
  4.8e-14). The C and the port raise overflow from there in every mode.
- The pole: the C and the port overflow for |x| < 2^-1024 and for -2^-1024 in
  every mode, and for +2^-1024 in nearest and upward only (table rows
  `two-pow-minus-1024`, `minus-two-pow-minus-1024` and `least-subnormal`: the C and
  the port compared with them).
- Underflow for a negative non-integer from -171.5 down (table rows
  `minus-170-and-half`, none, and `minus-171-and-half`, underflow: the C and the
  port).

### Speed (one run, `./bm`, 12 and 1 cores, nearest and the directed modes)

One `./bm --functions tgamma --rounding nearest,upward,downward,towardzero`
run under the shared lock; the machine's load average was 74 at the start and
38 at the end (so the numbers are noisy: the spread of a case is 2 to 32%).
Ratios of Rust (`NAME_with::<mode>`, the default build) to the C (run under
`fesetround`, `-frounding-math`), median of 11 samples:

| mode | 1 core latency | 1 core throughput | 12 cores latency | 12 cores throughput |
| --- | --- | --- | --- | --- |
| nearest | 0.95 | 0.98 | 0.95 | 0.98 |
| upward | 1.00 | 1.07 | 0.98 | 1.05 |
| downward | 1.01 | 1.04 | 1.00 | 1.00 |
| toward zero | 0.97 | 1.09 | 1.02 | 1.04 |

The bar is 1.10: every cell is under it in this one run. A second run was not
made, and the one-core downward throughput of the other build (`rust-fast`)
read 1.33 with a spread of 32%.

## lgamma

`lgamma`, `lgamma_with::<R>` and `lgamma_status::<R>`, a translation of
`cr_lgamma`, built as tgamma is (the fast paths in round-to-nearest with
the same `decide`; the accurate path, `as_lgamma_accurate` and its helpers, with
every operation in the mode through `F<R>`).

### Comparison with the C (shown by the oracle)

At CORE-MATH 441f0ee7 the oracle compared 14,277,558 distinct inputs
(14,315,519 rows including 1,618,159 worst cases, special
values, integers and half-integers, the C's table of exceptions, 12 million
random): 0 mismatches in the four modes and in the flags, with the FMA
instruction and with `libm::fma`. Rounding digests nearest, upward, downward,
toward zero: 9df2315397b04859 3cb05a57dc945a26 853c2a28224a7dd6
17ca386ea0d61e04. The C and the port both equal the hand-written IEEE 754
table (46 rows, four modes). The C raised no underflow on any input. An
instrumented run of the port's oracle in the directed modes reached the
below-2^-969 product branch of its `F` for none of the lgamma or tgamma inputs
(the branch no longer exists: see "How the modes are done here").

### Central interval regression

At `0x1.06200cb0ce568p+0` the previous C pin returned
`-0x1.b54cba7057a7ep-7` toward zero, one ulp below the correct
`-0x1.b54cba7057a7dp-7`. Both endpoints of a 400-bit MPFR enclosure
round to the latter value. Upstream added this worst case in 8ef826f5
and widened the error bound to `|fh| * 0x1.c6p-64 + 0x1.36p-80` in
940a911b. The Rust port applies this bound before reflection.

The original Rust result was already correct because the fast evaluation
uses round-to-nearest even in directed modes. The test in `tests/known.rs`
checks values, signs and flags against MPFR. The unit test
`central_interval_dispatch` also checks nearby inputs that need the
accurate path with the new bound and a nearby input that stays fast.
The `lgamma-old-central-bound` control restores the previous bound and
requires the dispatch test to fail.

### The sign of gamma

The C stores the sign of gamma(x) in `signgam`. `lgamma_sign`
(`src/lgamma/sign.rs`) computes it for `lgamma_r`, `lgamma_r_with` and
`lgamma_r_status`. The value-only functions do no sign work. A unit test
compares the sign with the C's `signgam` through `oracle evalsign` in all
four modes and compares the logarithm and flags with the value-only API.

### Findings

- The C keeps the test of its table of exceptions in an `unsigned`, so only
  the low 32 bits of a mantissa are compared (`ft`, lgamma.c). The port does the
  same (`as u32`, accurate.rs). Not a wrong result of the C (no deviation); the
  comparison with the C is the reason for reproducing it (the agent that wrote
  the port reported 33 directed-mode differences without it; not re-run here).
- No C deviation was found. For the two arguments below the overflow limit
  (0x7f5754d9278b51a6 and a7) the agent that wrote the port computed the value
  with a 300-bit MPFR `lgamma` and found them finite (reported, not re-run
  here); the C's results and flags for them equal the table.

### Speed (one `./bm` run under the shared lock, load average about 124)

Ratios Rust/C, `rust-default`, median of 11 samples; the spread of a case is 8
to 49%, so this run is too noisy to decide the cases near the bar:

| mode | 1 core latency | 1 core throughput | 12 cores latency | 12 cores throughput |
| --- | --- | --- | --- | --- |
| nearest | 1.01 | 1.04 | 1.00 | 1.06 |
| upward | 1.03 | 1.17 | 1.05 | 1.21 |
| downward | 1.15 | 1.09 | 1.08 | 1.19 |
| toward zero | 1.11 | 1.21 | 1.10 | 1.22 |

Directed-mode throughput is over the 1.10 bar in this run (1.09 to 1.22). I did
not find where the cycles go; the cause is not shown.
