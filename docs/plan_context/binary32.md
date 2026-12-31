# binary32: the foundations, and the recipe for the other functions

Built on 2026-12-13 with three pilot functions, `expf`, `logf` and `sinf`, so that
the other 39 functions of `src/binary32` (42 at the pin) can be ported in parallel
by following the same steps. This file is the design, the evidence for each pilot
and the recipe.

## Rounding in the port

The caller of CORE-MATH selects a mode with `fesetround`. In Rust, use the
type parameter `R` for each operation in that mode, including intermediate
double arithmetic, tests that depend on rounded values and conversion to
float. A shortcut needs a proof regardless of the number of arguments.
Exhaustive comparisons supplement the proof or the emulation.

The first pilot ran the main paths of `expf` and `logf` to nearest. Their
final bits matched, but intermediate results such as the table index of
`expf(1)` differ. Both paths now emulate the C operations. The first
`sinf` experiment also exposed wrong final bits near a float boundary.
Those inputs remain in `tests/oracle32` (`sinf_extra`).

- The small branches of `sinf` and the conversion are float arithmetic in the mode:
  `fma32`, `mul32`, `add32` (below).
- A function of two arguments (`atan2f`, `powf`, `hypotf`, `compoundf`) cannot be
  compared exhaustively (2^64 pairs): it emulates operations throughout, as binary64's
  `pow` and `atan2` do, with the random and special inputs of `tests/oracle32` (their
  worst-case files, `atan2f.wc`, `powf.wc`, `hypotf.wc`, `compoundf.wc` and
  `atan2pif.wc` are at the pin) as its evidence. `tests/oracle32` has the shapes of one
  argument only (`Port32::One`, `StatusPort32::One`); the first two-argument port adds
  `Two` to `tests/support/ports32.rs`, an arity to `Case`, the second argument to the
  inputs, to the MPFR program and to the oracle's `eval`, as the binary64 harness
  has them.

## What was built

- `src/rounding/single.rs`: `to_f32::<R>(d)` (a double to a float in the mode, exactly:
  overflow, the subnormal range, ties, the infinities and zeros; the nearest float
  `d as f32` and a step to its neighbor), and the float operations of the C in the
  mode: `mul32` (the product of two floats is exact in a double), `add32` (rounded in
  the mode to a double and then to a float, which equals one rounding in a directed
  mode, proof in the comment), `fma32` (`fmaf`: to nearest the crate's `fmaf` of
  `src/fma.rs`, else the product plus `c` rounded to odd in a double, then to float:
  Boldo and Melquiond; an infinite or NaN operand takes the fused multiply-add to
  nearest, and an exact zero the sign of the mode from `round_sum`). Unit tests
  compare each with integer arithmetic on four million conversions and a million
  operations, in each mode, with and without the hardware fused multiply-add, and
  `fma32` on zeros, exact cancellations, infinities, NaNs and an overflow with glibc's
  `fmaf` under `fesetround`. Not yet there, to add when a function needs them: `div32`,
  `sqrt32` (`sqrtf` of `rsqrtf`, `powf`, `compoundf`), each exact in a double to
  nearest for the quotient or root of two floats, so the directed-then-directed argument of
  `add32` covers them.
- `src/nan.rs`: `DEFAULT_NAN32` (`0x7fc00000`) for an invalid operation and
  `quieted32` for a NaN argument (quiet bit `0x00400000` set, sign and payload kept):
  the rules of binary64 on a float's bits. The C's `x + x` and `0.0f/0.0f` have the
  target's bits (on x86-64 the default NaN is `0xffc00000`); the oracle holds the
  port to the rule on every NaN result.
- `src/{expf,logf,sinf}/`: `mod.rs` (the C, with the mode as the type `R`; `NAMEf`
  is `NAMEf_in::<Nearest>`, `NAMEf_with::<R>` dispatches to one function for each
  mode so that the plain function keeps the code of the C's), `status.rs`
  (`NAMEf_status::<R>`, the flags decided from the function's logic and held to the
  C's by the oracle and the campaign), `tables.rs` (generated from the pinned C by
  `tools/tables`, whose manifest takes `binary32/DIR/NAMEf.c` for a file of
  `src/binary32`). `sinf` has `big.rs` (the reduction of an argument above 2^26 with
  128-bit integers, and its evaluation).
- Public names are the C's: `expf`, `expf_with::<R>`, `expf_status::<R>`, flat in
  the crate root like binary64's (the owner has not been asked; reversible, in
  `src/lib.rs` and `tools/coverage/generate.lua`, which maps an export `NAMEf` to the
  function directory `NAME` of binary32 and `NAME` to binary64's).
- `tests/oracle32/`: the binary32 oracle. `oracle32.c` is built by
  `tests/core-math/oracle-build.sh` (the only way the oracles are built) from the C
  of `src/binary32/DIR/NAMEf.c` for each line `NAMEf DIR` of
  `tests/oracle32/functions.txt`; `eval`, `evalm MODE` and `evalf MODE` as the
  binary64 oracle's, on 32-bit words, plus `digest` and `dump` for the campaign. The
  Rust side (`main.rs`, `cases.rs`, `inputs.rs`, `compare.rs`, `run.rs`) has
  the tests of every function of the registry `tests/support/functions32.rs`: the
  plain function, `NAMEf_with` in each mode and `NAMEf_status` in each mode (result
  and flags against the C, on the special values and 12 million random inputs of
  three kinds, `oracle32-compare`, `-rounding` and `-status` lines), and the C against
  the table of IEEE 754's flags (`tests/support/binary32/NAMEf_status.txt`, written from
  the standard and the mathematics, and checked against MPFR: no difference). A
  difference from the C is accepted only if MPFR shows the port right and the C wrong,
  and is then counted against `tests/oracle32/deviations.txt` when MPFR confirms a C error.
- `tests/mpfr/univariate32.c`: the independent adjudicator (MPFR, binary32's exponent
  range, tininess after rounding), built once for each function.
- `tests/status_tables32.rs`: the port against the tables of flags.
- `tests/core-math/verify32.sh`, `controls32.sh` and `functions32/NAME.sh`: what
  `check.sh` requires of the binary32 logs and the controls of each function.
- `tools/exhaustive32/run.sh` (the campaign), `control.sh` (its controls) and
  `examples/exhaustive32.rs` (the Rust side).
- `benchmarks/math/run32.sh`, `perf32.c`, `examples/perf32.rs` and `./bm32`: the
  benchmark of the binary32 functions, as `./bm`.
- `tools/coverage/generate.lua` lists the binary32 functions as ported, and
  `README.md` has a section on them.

## The exhaustive campaign

`tools/exhaustive32/run.sh [--functions "expf logf sinf"] [--threads N] OUT_DIR`
(from the repository, inside `nix develop`; it re-executes itself there): the 2^32
inputs are 256 chunks of 2^24. The C (`oracle32 digest MODE FUNCTION FIRST LAST`) and
the port (`exhaustive32 digest ...`) print, for each chunk, an FNV-1a digest of the
results and flags of its inputs in order (a NaN counts as one value, the port's NaN
bits are checked against the rule on the spot, `rule=`), the number of NaN results and
the number of inputs that raised each flag. The two are equal line by line, in each
mode, with the hardware fused multiply-add and with `libm::fma` (the port is built
twice). For a chunk where they differ, the C's results are dumped and the differing
inputs are listed with MPFR's result and flags and a verdict: `c-wrong` (the port is
MPFR's: a deviation of the C, to count in `deviations.txt` and report upstream),
`port-wrong` (the C is MPFR's: fix the port, emulating the step), `both-wrong`. The
oracles are built by sourcing the tree's own `tests/core-math/oracle-build.sh`.
The campaign took about 12 minutes with 12 threads for the three functions in all four
modes and both builds (a C pass of 40 s to 1 min per mode and function on one core
for each 64 chunks; `libm::fma` makes the emulating `sinf` port slower).

`tools/exhaustive32/control.sh OUT_DIR` makes the port or the C's digest program wrong in
eight ways (a conversion moving the wrong way, a tiny argument's plain sum, a flag
decision, the overflow threshold of the flags, a NaN argument, one of `sinf`'s hard
cases, the digest without the flags, the C's flags not read) and requires the line of
a chunk that reaches the change to differ: all eight do. (The first campaign run is a
control in itself: it found `sinf`'s directed differences, with MPFR's verdicts.)

### Historical pilot results

| Function | Mode | Inputs | Differing chunks, fma / libm | NaN-rule violations | NaN results | invalid | divide by zero | overflow | underflow | inexact | sha256 of the 256 digest lines |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `expf` | nearest | 2^32 | 0 / 0 | 0 / 0 | 16777214 | 8388606 | 0 | 1020169704 | 1020351408 | 4278190078 | `21833b0f20366de8ac1eee7c68cef6028cc438e957e23464ab7bf40f70a792ec` |
| `expf` | upward | 2^32 | 0 / 0 | 0 / 0 | 16777214 | 8388606 | 0 | 1020169704 | 1020351408 | 4278190078 | `4937a12d826da4fdb1902309eed65898c7883edf03e8080e53bcdda22ee8777d` |
| `expf` | downward | 2^32 | 0 / 0 | 0 / 0 | 16777214 | 8388606 | 0 | 1020169704 | 1020351408 | 4278190078 | `061fc16205adbf38364b3829bb2736f6fb374f0e39cea1ce1d233dd3b81d61dc` |
| `expf` | towardzero | 2^32 | 0 / 0 | 0 / 0 | 16777214 | 8388606 | 0 | 1020169704 | 1020351408 | 4278190078 | `0702317346b8f942ad53e758674138fadd1d277a4e3536a2723f1dcbf5963cb1` |
| `logf` | nearest | 2^32 | 0 / 0 | 0 / 0 | 2155872254 | 2147483646 | 2 | 0 | 0 | 2139095038 | `5ae4804401dadf35941b4e3fc7f4c351a9b69087e9c28381f4a321b53448bce6` |
| `logf` | upward | 2^32 | 0 / 0 | 0 / 0 | 2155872254 | 2147483646 | 2 | 0 | 0 | 2139095038 | `7c9cb4fd22064b7c4789e8f809bf89df6e4eb744748c05efd2ba0a099c2539c9` |
| `logf` | downward | 2^32 | 0 / 0 | 0 / 0 | 2155872254 | 2147483646 | 2 | 0 | 0 | 2139095038 | `cc4718479e0e4cc07ba56650477af3e48a956129c0ed6a1c7234387fa63cdf65` |
| `logf` | towardzero | 2^32 | 0 / 0 | 0 / 0 | 2155872254 | 2147483646 | 2 | 0 | 0 | 2139095038 | `d3f136950614ad0f45193fe994afbc58663e969fa8ddd49e8054c2db442422e1` |
| `sinf` | nearest | 2^32 | 0 / 0 | 0 / 0 | 16777216 | 8388608 | 0 | 0 | 16777214 | 4278190078 | `bcc42d40453146d622d1af47fa112b606241c921ff9ece146b1c38a85a305888` |
| `sinf` | upward | 2^32 | 0 / 0 | 0 / 0 | 16777216 | 8388608 | 0 | 0 | 16777215 | 4278190078 | `d59dfc0df89bc7a8ac367e1b71a7f195a0adc37beb7b437477d50a3227a1dc7b` |
| `sinf` | downward | 2^32 | 0 / 0 | 0 / 0 | 16777216 | 8388608 | 0 | 0 | 16777215 | 4278190078 | `87c7832d3e500362bc5550e4c339a80d3a66da0a69a9df8bd708039e2936e3f1` |
| `sinf` | towardzero | 2^32 | 0 / 0 | 0 / 0 | 16777216 | 8388608 | 0 | 0 | 16777216 | 4278190078 | `cdcd3b54acf444589df9544e43fc67993b02750a9fa59d869afe9ce096633401` |


These digests describe the original pilot. A change to the arithmetic
requires a fresh comparison before claiming exhaustive coverage.

## The recipe for a binary32 function

1. Read `src/binary32/DIR/NAMEf.c`. Identify each double operation to
   emulate, including the main path, tests and final sums (`round_sum`,
   `round_product`, `round_fma`, `round_div`, `sqrt`), a float operation
   (`mul32`, `add32`, `fma32`; `__builtin_fmaf` and `fmaf` are `fma32`), the final
   conversion (`to_f32`), and the special results: `x + x` of a NaN is `quieted32(x)`,
   `0.0f/0.0f` and `x - x` of an invalid operation is `DEFAULT_NAN32`, `-1.0f/0.0f`
   is `f32::NEG_INFINITY`, an overflow `0x1p127f * 0x1p127f` is
   `mul32::<R>(big, big)`, `roundeven` (the instruction, mode independent) is
   `crate::round_ties_even`. A function the C computes with integer arithmetic only
   needs only `to_f32` at the end.
2. Tables: add `tools/tables/manifest/NAMEf.lua` (copy `expf.lua`: `c =
   "binary32/DIR/NAMEf.c"`, kinds `f64`, `u64`, a struct needs an exemption in
   `exempt.lua`), run `nix develop -c luajit tools/tables/generate.lua --c $CORE_MATH
   --crate . --write --new`, and set the module's `//!` line.
3. `src/NAMEf/mod.rs` and `status.rs` as `src/expf`: the translated header (the
   copyright of the C file, verbatim, then `ExNative translated this file into Rust from
   src/binary32/DIR/NAMEf.c ...` and the source map: the notices check reads both),
   `NAMEf`, `NAMEf_with::<R>` (one `#[inline(never)]` function for each directed mode,
   `NAMEf` itself for `Nearest`) and `NAMEf_in::<R>`. Export the three in `src/lib.rs`
   (`mod NAMEf;` and `pub use`). The flags in `status.rs` are decided from the function's
   logic, as `src/expf/status.rs` does (tininess after rounding below 2^-126, overflow
   beyond the largest float): write them from IEEE 754, then let the campaign tell where
   the C disagrees.
4. Registry: a line in `tests/support/functions32.rs`, a line `NAMEf DIR` in
   `tests/oracle32/functions.txt`, a case in `tests/oracle32/cases.rs` (thresholds: the
   bits where the C changes branch; the exponents and the interval of the random
   inputs; extra special inputs), the table `tests/support/binary32/NAMEf_status.txt`
   (cross-check it row by row against the output of the MPFR program,
   `tests/mpfr/univariate32.c` built for the function as `oracle-build.sh` builds it, which
   gives the flags in each mode: the three pilot tables agree with it on every row), the
   MPFR function in `oracle-build.sh` is `mpfr_DIR` (a function that has another
   MPFR name needs `-DMPFR_FUNCTION` set from a third column of `functions.txt`),
   a benchmark domain in `benchmarks/math/run32.sh`, controls in
   `tests/core-math/functions32/NAMEf.sh` (each rounding or flag decision made wrong,
   a table row; a table constant must be changed by more than the C's own margin, or
   no binary32 result changes: see the header of `expf.sh`), the README coverage
   table (`luajit tools/coverage/generate.lua --c $CORE_MATH --write`) and `NOTICE`
   (`tests/core-math/notices.sh --notice . > NOTICE`).
5. Run the campaign for the function: `tools/exhaustive32/run.sh --functions NAMEf
   OUT`. All chunks equal: record the digests as above. Differences: read the verdicts.
   `port-wrong` on inputs where the exact value is within a double-ulp of a float or a
   boundary: emulate the operations of that evaluation in the mode (as `sinf`'s
   `polynomials`), add the inputs to the case's special inputs and a control that makes
   that step plain, rerun. `c-wrong`: the C is wrong there; count it in
   `tests/oracle32/deviations.txt`, report it to CORE-MATH with the input and MPFR's
   result, and keep the port MPFR's. Never loosen a comparison.
6. Checks, as for this pilot: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
   the unit tests, the oracle and table tests with `-C target-feature=+fma` and without
   (the digests must be equal), the controls, `tests/core-math/{notices,coverage,tables}.sh`,
   the machine code of the plain function against the C's (`-O3 -march=x86-64-v3`), and
   at tiny counts `./bm32 --count 1000 --repeat 1 --samples 9 --functions NAMEf` for
   the wiring (no timing runs by day).

Things the pilot did not meet and the others will:

- Functions with `double` division, `sqrt` or `__builtin_fma` in the main path (the
  `asin`/`acos` family, `atan2f`, `hypotf`, `powf`, `compoundf`, `rsqrtf`): use
  `round_div`, `sqrt` and `round_fma` of `src/rounding.rs` in the mode, then `to_f32`.
- A function whose result is exact for some arguments (`exp2f`, `exp10f`, `cbrtf`,
  `rsqrtf`, `hypotf`, `powf`, `exp2m1f`, `tgammaf` at the small integers): the inexact
  flag must be cleared there; the campaign shows where the C raises it, and the table
  rows are written from the mathematics.
- Functions built on a lookup table the C scans (`as_sinf_database`): keep the table
  and the order of the comparisons; a hard case is an input of the special inputs.
- `sincosf` has two results (`Port32::Pair` and `StatusPort32::Pair` to add, as in
  `tests/support/ports.rs`).
- `errno`: not ported (derived from the flags in a future C layer), as for binary64.

## What is not covered

- The exhaustive comparison is outside `./test` (it takes minutes per function).
  `./test` runs the oracle's special and random inputs, the tables and the controls;
  a change to a binary32 port must rerun the campaign for it.
- The original pilot predates the directed rewrite. Its machine code of the plain functions is the
  C's size or less (x86-64-v3, opt-level 3, fat LTO, instructions: `expf` 86 against
  `cr_expf` 114; `logf` 87 and 21 for `special` against 96 and 23 for `cr_logf` and
  `as_special`; `sinf` 67, `as_sinf_big` 45, `rbig` 52 and `as_sinf_database` 38 against
  80, 59, 84 and 35). The directed modes of `sinf` emulate
  every double operation with `round_sum` and `round_product` (each a fused
  multiply-add or a few operations), so they are much slower than the C under
  `fesetround` (a wiring run at 1000 inputs, not a measurement, showed an order of
  magnitude; expf and logf showed 1.1 to 3.7 times); the fast test `round_pair`/`decide` of binary64 could replace them
  once a function's rounding test is isolated, as in `src/log`.

## Functions of two arguments

CORE-MATH supplies five binary32 functions of two arguments. The Rust
entry points keep the C argument order, including `atan2f(y, x)`. Each
function has a plain form, a `_with::<R>` form and a `_status::<R>` form.
The README coverage table shows which are available.

There are 2^64 pairs. Sampling can catch errors but cannot establish
equivalence. The translation emulates each mode-sensitive sum, product,
quotient, fused multiply-add, square root and conversion using the
helpers in `src/rounding`. A plain operation needs a reason that its
result is exact or its use is equivalent in every mode. For example,
the product of two finite floats fits exactly in a double.

The oracle checks each mode on the upstream worst cases, special pairs
and 12 million random pairs of three kinds. It compares result bits
and all five flags. Hardware FMA and libm builds must agree in digest.
For NaNs it checks the quieted payload of the first signaling argument,
or the first NaN when both are quiet. MPFR independently checks every
row of the status tables and adjudicates each difference with the C
implementation. The controls in `tests/core-math/functions32` document
which single-operation mutations these inputs do and do not detect.

### hypotf

The squares of finite binary32 operands fit in 48 bits. Near a rounding
boundary, the port computes a residual and corrects the square root in
double-double arithmetic. The status calculation compares the exact
sum of squares as a TwoSum pair against squared thresholds. This keeps
Pythagorean results exact and distinguishes overflow and underflow in
each mode. The table has 55 rows.

### atan2f

The fast path approximates the arctangent of the smaller magnitude divided
by the larger one. The port emulates the rational approximation, quadrant
correction, tiny ratio branch and double-double refinement in the requested
mode. A zero angle is exact. At the normal boundary the underflow test
compares |y| with T |x| for a mode-dependent threshold T. The product has
at most 49 bits and fits exactly in a double.

### Why the underflow thresholds work

Let `T` be the boundary for rounding to the least normal float with
unbounded exponents, using the result sign and rounding mode. The three
values are `0x1.ffffffp-127`, `0x1.fffffep-127` and `2^-126`. For positive
finite `x` and finite nonzero `y`, put `z = |y| / (x T)`. If `z >= 1`,
its reduced denominator is below `2^49`. The significands in the
denominator have at most 24 and 25 bits. If a power of two increases
the denominator, the numerator has at most 24 bits and bounds it.

For `atan2f`, equality at `z = 1` gives an angle strictly below `T`.
The next possible ratio above one exceeds one by at least `2^-49`.
For `atan2pif`, the following fractions enclose π with more than
`2^-105` to spare on each side.

```text
428224593349304 / 136308121570117 < π < 1424428998574701 / 453409832413204
```

To check this, bound π between `P / 2^126` and `(P + 1) / 2^126` for
`P = 0xc90fdaa22168c234c4c6628b80dc1cd1`. These bounds follow by
bracketing each arctangent in `16 atan(1/5) - 4 atan(1/239)` with its
first 32 and 33 alternating terms. Cross multiplication gives the
stated margins. The cross products of the two fractions differ by
one, so any fraction strictly between them has denominator at least
the sum of their denominators, 589717953983321, greater than `2^49`.
Thus truncating π at 126 fractional bits preserves the comparison.

Finally, for `b = 1` or `b = π`, compare the angle at
`t = (b + 2^-105) T`. Integrating `u² / (1 + u²)` from zero to `t`
gives `0 < t - atan(t) < t³/3`. Dividing this error by `T` gives
less than `64 × 2^-252 / 3`, below `2^-105`. Monotonicity handles
all larger ratios. For `z <= b` the angle is strictly below `b T`.

### atan2pif

The quadrant correction uses fractions of a half turn. The axes, diagonals
and infinite arguments give exact fractions. The underflow comparison
uses a 126-bit approximation of pi. The double-double product helpers in
`src/rounding/dd_pair.rs` have different preconditions from the ones in
`src/rounding/dd.rs`.

### powf

The port computes exp2(y log2 x) with a double-double fallback near
rounding boundaries. A square root of an integer significand is exact
precisely when the integer square root squared returns the significand.
This test is independent of the rounding mode. The status form uses
`Flags` in `src/rounding/record.rs` to clear intermediate flags where
the result is exact. At revision `441f0ee7` the C oracle needs
`CORE_MATH_CHECK_INEXACT` for that behavior, including powf(9, 0.5).
The speed comparison uses upstream's default value-only build. It
compares result digests and reports status overhead separately.

### compoundf

The accurate path computes 2^(y log2(1+x)). For positive x below
2^-52, downward and toward-zero binary64 addition can lose the entire
addend. The exactness test excludes this interval, |x| = 2^-53 and
|x| >= 2^53. The status table checks both boundaries.
For x = 2^e with e >= 80 and e y integral in [-149,127], the sign of y
determines which side of the exact power of two contains the answer.
The port follows the C correction and rounds the final float in the mode.

For 22 pairs with 2^-53 < x < 2^-52, the C fast path returns the
correct value but loses inexact in downward and toward-zero modes.
The underlying power has an odd factor in its denominator for negative
integer y, or more than 24 significant bits for the large positive
integer exponents tested. The table also covers four nearby pairs
where the final conversion must round down on the accurate path.

At `441f0ee7` the C accurate path still exits on ten pairs in each
directed mode. In each pair x = g^n exactly for a float g and n = 2 or 4.
The n-th root of 1+x exceeds g by less than g/x, below half an ulp.
Only upward rounding increments g. All modes raise inexact. The table
records the ten pairs, their expected result bits, flags and the affected
C modes. MPFR checks all 119 rows in all modes. The oracle intercepts the
C exit with `-Dexit=oracle_exit` and counts it as a missing result and
flag set. An upstream fix changes the expected deviations and fails
the check until reviewed.

The Rust fallback handles these cases by recognizing an exact power.
If a future ambiguous pair fails that recognition it returns the lower
endpoint of the rounding test. Correct rounding in that hypothetical
case remains unproved.
