# binary16: the foundations, and the recipe for the other functions

Built on 2026-12-13 with three pilot functions, `expf16`, `logf16` and `sinf16`, so that the
other 40 functions of `src/binary16` (43 at the pin) can be ported in parallel by following the
same steps. This file is the design, the evidence for each pilot and the recipe. It follows
`binary32.md`, whose route 1 (emulate every operation of the C in the mode) is the one taken.

## Types and the API

Rust's `f16` is a primitive type behind a feature gate on the pinned nightly toolchain
(`rust-toolchain.toml`). The binary16 functions are behind the optional cargo feature `f16`
(`Cargo.toml`), which turns the gate on (`#![cfg_attr(feature = "f16", feature(f16))]` in
`src/lib.rs`), so the default crate builds without it. The check builds and tests both ways:
`tests/core-math/static-checks.sh` runs clippy with the feature, `check.sh` runs the unit tests,
`tests/oracle16` and `tests/status_tables16` with it (the tests and the benchmark program are
cargo targets with `required-features = ["f16"]`), and `checks.targets` builds the library with
it for the host target (not yet for the other targets of ExNative: untried).

Names follow binary32's: `expf16(x: f16) -> f16`, `expf16_with::<R>(x)` for the four rounding
modes, `expf16_status::<R>(x) -> (f16, Status)`, flat in the crate root, the C's names
(`cr_expf16`) without the prefix. The port does no arithmetic on `f16` values (LLVM may promote
an operation to float and round each step, and the bits are what matter): it uses
`from_bits`/`to_bits`, the casts `as f16` and `as f32`, `f64::from(f16)`, and the float and double
helpers. (`f32::from(f16)` is still unstable; `x as f32` is not.)

## What the C does

The first three translations use tabulated binary32 values. The main
operations are a product for exp, a sum for log, and a product followed
by a fused multiply-add for sin. The port rounds each operation in the
requested mode and then rounds the result to binary16.

At revision `441f0ee7`, exp handles NaNs with `x + x`. Log raises division
by zero through a division for either signed zero and preserves negative
quiet NaNs. Sin explicitly raises invalid for infinities and signaling
NaNs whose table entries alone would miss the flag. Two finite inputs
with magnitudes encoded as `0x658c` and `0x6429` use separate constants.

## The route: exact emulation

Every float operation of the C is rounded in the mode as the C rounds it (`mul32`, `add32`,
`fma32` of `src/rounding/single.rs`), and the conversion to binary16 is exact in the mode
(`to_f16` below). The tables are the C's, generated. Exhaustion (65,536 inputs a mode) is
cheap here and is the oracle's check of the port, but it is not what the port rests on:
no step is computed to nearest where the C rounds in the mode. Every shortcut needs a proof.

The two roundings are not exercised by the C's own tables on any argument (the results of the
emulated product and of a plain float product followed by the directed conversion agree on
every input of the three functions, checked by controls that made the product plain and found
no input), so each port has a private `finish` (the last operations of the C) and a unit test
with operands made for it: a product that to nearest is a float equal to a binary16 value and
directed is not (`expf16`, `sinf16`), a sum likewise (`logf16`), and a fused product that is
not a rounded one (`sinf16`). The expected results are written from the exact arithmetic
(1 - 2^-26, 1 + 3 * 2^-26 and so on), not from the port.

## What was built

- `src/rounding/half.rs` (+ `half/tests.rs`): `to_f16::<R>(x: f32)` and
  `to_f16_from_f64::<R>(d: f64)`, a float or a double converted to binary16 in the mode, exactly
  (overflow, the subnormal range, ties), by the nearest value (`as f16`, a single rounding for
  both widths: a double is not rounded through a float, which would round twice and is tested)
  and a step to its neighbor. Unit tests compare them with an integer reference on 5 million
  conversions and every float pattern class, in each mode, and `next_up16`/`next_down16` with
  the order of the values on all 65,536 patterns. The flags are decided in each function's
  `status.rs` from IEEE 754.
- `src/nan.rs`: `DEFAULT_NAN16` (`0x7e00`) and `quieted16` on the bit pattern (so that the rule
  exists with or without the feature). The rule is that of the other formats: an invalid operation
  returns the positive quiet NaN with zero payload, a NaN argument itself quieted. Where the
  C's NaN differs (`logf16`'s signaling-NaN constant added to a negative argument, a
  table's NaN with the target's bits) the port follows the rule, and the oracle holds every NaN
  result of the port to it, as for binary64.
- `src/{expf16,logf16,sinf16}/`: `mod.rs` (the C, with the mode as the type `R`; `NAMEf16` is
  `NAMEf16_in::<Nearest>`, `NAMEf16_with::<R>` one `#[inline(never)]` function for each directed
  mode), `status.rs` (`NAMEf16_status::<R>`: the flags of IEEE 754 decided from the function's logic,
  not those of the C), `tables.rs` and its siblings, generated.
- `tools/tables`: the kind `b32` (a float of the C's `b32u32_u`, written `{0x1.8p+1}`, `{0}` or
  `{.u = 0x7f800000}`, as the bits of the float, 8 hexadecimal digits, which rustfmt packs 8 to a line).
  A literal in the normal range must be exactly a float; a subnormal one is rounded to nearest as
  the C compiler does (`0x1.07b712p-127` has 25 bits).
- `tests/oracle16/`: `oracle16.c` (built by `oracle-build.sh` from `src/binary16/DIR/NAME.c` for each line
  `NAME DIR` of `functions.txt`: `eval`, `evalm MODE`, `evalf MODE`, on 16-bit words), and the Rust side
  (`main.rs`, `compare.rs`, `run.rs`). The inputs are all 65,536 patterns. For each function and mode:
  the plain function and `NAME_with` against the C under `fesetround` (`oracle16-compare` and
  `oracle16-compare-rounding` lines, with a digest), `NAME_status` against the C's result and flags
  (`oracle16-compare-status`), the C against the table of IEEE 754's flags
  (`tests/support/binary16/NAME_status.txt`, written from the standard and the mathematics), and
  **MPFR against both on every input** (`oracle16-mpfr`: the port must be MPFR's, results and flags,
  and the C's differences are counted). MPFR is `tests/mpfr/univariate16.c` (11 bits, exponent
  range -23 to 16, `mpfr_subnormalize`, tininess after rounding). A difference of the C from the
  port is accepted only where MPFR sides with the port, and is counted against
  `tests/oracle16/deviations.txt`; the check (`tests/core-math/verify16.sh`) requires `total=65536` in every
  line, the same digests with the hardware fused multiply-add and with `libm::fma`, and the flags the
  table says are reached.
- `tests/support/{functions16,ports16,status_table16}.rs`, `tests/status_tables16.rs`: the registry
  (one line per function, read by the oracle, the table tests and the benchmark), the shapes of the
  ports (`Port16::One`; a function of two arguments adds a shape), the tables of flags.
- Controls (`tests/core-math/controls16.sh`, `functions16/NAME.sh`): each rounding and flag decision made
  wrong, a table entry changed by 2^-4, an index wrong, the oracle pointed at the wrong function, a
  row of a table of flags, the NaN rule; each must fail with the harness's own message. `lib.sh` gives
  the targets whose name ends in 16 (and the unit tests of the binary16 code) the `f16` feature.
- `examples/perf16.rs`, `benchmarks/math/{perf16.c,run16.sh}`, `./bm16`, `flake.nix`'s `benchmark16`: the
  benchmark, as `./bm32` (its latency kernel adds `0 * acc` in float, as the C's, to do no `f16`
  arithmetic).
- `tools/coverage/generate.lua`: binary16's exports are listed by the C's names (`expf16`), as binary32's.

- `tools/binary16/`: `check.sh` (the focused checks: format, lints with and without the feature, the unit tests and
  the oracle in both fused multiply-add builds), `run-controls.sh` (the controls in the lanes of `lib.sh`), `asm.sh`
  (the machine code against the C), `cmp-builds.sh` (the two builds of the C against each other), and `flags-repro.sh`
  (the inputs for the earlier flag regressions).

## The recipe for a binary16 function

1. Read `src/binary16/DIR/NAMEf16.c` and the machine code of its operations
   (`cc -O2 -ffp-contract=off -frounding-math -S`): which operations are `float` (a product, a
   sum, `fmaf`: `mul32`, `add32`, `fma32` in the mode), which are `double` (`round_sum`,
   `round_product`, `round_fma`, `round_div`, `sqrt` of `src/rounding.rs`, then `to_f16_from_f64`),
   and the conversion to `_Float16` (`to_f16`, or `to_f16_from_f64` for a double: one rounding).
   A branch that returns a constant is the constant converted in the mode.
2. Tables: `tools/tables/manifest/NAMEf16.lua` (copy `expf16.lua`: kind `b32` for a `b32u32_u`
   table, `f64`/`u64` for the others), one file per 2048 floats (500 code lines at most); run
   `nix develop -c luajit tools/tables/generate.lua --c $CORE_MATH --crate . --write --new`.
3. `src/NAMEf16/mod.rs` and `status.rs` as `src/expf16`: the translated header (the copyright of the C
   file, then `ExNative translated this file into Rust from src/binary16/...`), a private `finish` for the
   last float operations and conversion with a unit test of operands made to show each rounding, `NAMEf16`,
   `NAMEf16_with::<R>`, `NAMEf16_status::<R>`; the NaN rule (`quieted16`, `DEFAULT_NAN16`). Export the
   three in `src/lib.rs` behind `#[cfg(feature = "f16")]`, regenerate `NOTICE`
   (`tests/core-math/notices.sh --notice . > NOTICE`) and the README coverage table.
   The flags are IEEE 754's, decided from the function's logic: write them, then let `oracle16-mpfr` say
   where they are wrong (it must report `port_mismatches=0`).
4. Registry: a line in `tests/support/functions16.rs`, `NAMEf16 DIR` in `tests/oracle16/functions.txt`,
   the table `tests/support/binary16/NAMEf16_status.txt` (rows from IEEE 754 and the mathematics, checked
   against `tests/mpfr/univariate16.c`; `#! c_differs ROW MODE...` where the C differs), a domain in
   `benchmarks/math/run16.sh`, controls in `tests/core-math/functions16/NAMEf16.sh`.
5. Run `tests/oracle16`: results must be the C's on all inputs; the flags differences of the C from MPFR are
   counted in `deviations.txt` (the `status` and `mpfr` lines of every mode) and described. Report each to
   CORE-MATH with a reproduction. A result difference is `port-wrong` (emulate that step) or `c-wrong`
   (count it, report it, keep MPFR's).
6. The controls must all fail (`tools/binary16/run-controls.sh`: the lanes of `lib.sh` over the control files), and the
   plain function's machine code must be no larger than the C's.

Things the pilot did not meet and the others will: functions of two arguments (`atan2f16`, `powf16`,
`hypotf16`, `compoundf16`: all 2^32 pairs are still exhaustible at binary16, 4 billion per mode, outside
`./test`, as an additional check); `double` division and square root
(`round_div`, `sqrt`); `sincosf16` (two results: `Port16::Pair`); exact results (`exp2`, `exp10`, `cbrt`, `hypot`): the inexact flag
must be cleared there and `mpfr` shows where.

## bfloat16 (`binaryb16`): what it will need

CORE-MATH's bfloat16 functions (`src/binaryb16/DIR/NAME_bf16.c`, `__bf16 cr_NAME_bf16(__bf16)`) are the
same kind of function (43 of them, 65,536 inputs, a float or double computation and a conversion to
`__bf16`), so the same harness applies with a type that Rust does not have. Proposal, to settle with ExNative
before the first lands (not built): a newtype `Bf16(u16)` with `from_bits`, `to_bits`, `is_nan`, an exact `to_f32`
(the bits shifted left by 16) and `from_f32_with::<R>(f32) -> Bf16`, the conversion in the mode done on the
bits (a float's top 16 bits and a rounding decision on the low 16, which needs no hardware type at all),
exported functions `exp_bf16(x: Bf16) -> Bf16`, `exp_bf16_with::<R>`, `exp_bf16_status::<R>` (the C's names
without `cr_`), no cargo feature (a newtype needs no gate), `tests/oracle_b16` as a copy of `oracle16`
(`__bf16` in the oracle, `Port16` becoming generic over the element type: `One(fn(Bf16) -> Bf16)`), NaN bits
`0x7fc0` and quiet bit `0x0040`, and the MPFR program with 8 bits of precision and the binary32 exponent
range. What is not known: whether libgcc's `__truncsfbf2` honors the rounding mode and raises the flags (the
instruction `vcvtneps2bf16` of AVX512-BF16 always rounds to nearest), which the same two-build comparison as
`tools/binary16/cmp-builds.sh` would show.

## Pin comparison on December 29, 2026

The pilot used CORE-MATH revision `b438e5e4`. For every input pattern,
`tests/mpfr/univariate16.c` computes the four rounded results and flags.
Both C revisions agreed with those results in every mode, treating NaNs
as equal. The number of inputs with wrong flags was the same in each
mode for a given function.

| Function | Wrong flags at b438e5e4 | Wrong flags at 441f0ee7 |
| --- | ---: | ---: |
| expf16 | 992 | 0 |
| logf16 | 514 | 0 |
| sinf16 | 64 | 0 |

The earlier failures involved quiet NaNs for exp, negative quiet NaNs
and signed zeros for log, and infinities and signaling NaNs for sin.
The new tests expect zero deviations. The C builds with `-mfma` and
`-march=x86-64-v3` also agree on all result bits, including NaNs, and
flags in all 12 comparisons. The comparison program fails if either
the bits or the flags differ.

In the three-function pilot, exhaustive Rust oracle tests with hardware
FMA and libm agreed with C and MPFR in all modes. All 54 digests matched.
The port additionally checks NaN payloads according to its own rule.
These results do not measure performance or establish portability across
the entire target matrix. The `f16` build check currently targets x86-64
Linux with musl. The API reports flags and does not implement errno.

## Square root

The C widens the argument to binary32, computes `sqrtf` and narrows the
result to binary16. To emulate directed `sqrtf`, square the nearest root
in binary64. The square needs at most 48 significant bits, so an exact
comparison with the argument decides which adjacent float to use.
The midpoint needs at most 25 bits, so its square also fits exactly
in binary64. The unit test checks
both endpoints and the exact midpoint squared for every positive finite
half. A second check squares the final half in binary32 to decide inexact.
Both zero signs and positive infinity survive unchanged.

## Reciprocal square root

At `441f0ee7` the subnormal branch rounds the table entry to binary16.
The normal branch first rounds a binary32 product and then narrows it.
The status check uses the identity `x*y*y == 1` on positive finite inputs.
The product needs at most 33 significant bits and fits exactly in binary64.

The reference uses `mpfr_rec_sqrt`. Like CORE-MATH's own MPFR driver it
restores the minus sign at negative zero, keeping MPFR's division-by-zero
flag. Across all 65,536 inputs in each mode the C agrees on values, with
NaNs compared by class. Two cases account for 513 flag errors per mode.

* At `0x8000`, C returns a constant negative infinity without raising
  division by zero.
* At `0xfe00` through `0xffff`, C adds a signaling NaN to a quiet NaN
  and raises invalid.

Run `bash tools/binary16/flags-repro.sh` for examples. The oracle checks
the exact flags on each affected argument as well as the totals. Separate
controls make the Rust port repeat each C defect and require MPFR to
catch it. The unmodified C remains the comparison target.
