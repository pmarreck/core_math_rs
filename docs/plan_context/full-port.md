# The full CORE-MATH port

The owner decided on 2026-12-08 that core_math_rs ports all of CORE-MATH, not
only the 20 binary64 functions ExNative imported, and that directed rounding
and the exception status are in scope (INTENT.md gives the reasons).

## Inventory at the pin (2a0cf1c8)

Functions with an implementation upstream (a directory with its C file):

| Format | Functions | Ported | C type |
| --- | --- | --- | --- |
| binary64 | 41 | 20 | `double` |
| binary32 | 42 | 0 | `float` |
| binary16 | 43 | 0 | `_Float16` |
| bfloat16 (`binaryb16`) | 43 | 0 | `__bf16` |
| binary128 | 16 | 0 | `__float128` |
| binary80 | 8 | 0 | x87 `long double` |

That is 193 functions, 173 still to port. binary64 lacks acospi, asinpi,
atan2pi, atanpi, cbrt, cospi, exp10, exp10m1, exp2, exp2m1, expm1, hypot,
lgamma, log10p1, log1p, log2p1, rsqrt, sincos, sinpi, tanpi and tgamma.
binary32 adds `compound` to the binary64 set; binary16 and bfloat16 add
`compound` and `sqrt`. binary128 has acos, asin, atan, atan2, cbrt, cos, exp,
exp10, exp2, expm1, hypot, log, rsqrt, sin, sqrt and tan. binary80 has atan2,
cbrt, exp, exp2, hypot, log2, pow and rsqrt (its cos and sin are worst cases
only, without an implementation yet).

## Foundations, before the mass port

Every function will need these, so they come first and are tried out on a
few functions (exp, log, sin, pow) before the rest is ported with them.

### Rounding modes on the bits

The C follows the rounding mode the caller sets with `fesetround`: its
arithmetic rounds in that mode, its error analysis holds in every mode, and
it calls `fegetround` where a result depends on it (exp's overflow, for
example). Rust cannot do that soundly: LLVM compiles floating-point
operations for round-to-nearest, and running them under another mode is
undefined behavior, which may constant-fold, move or merge them. WebAssembly
has no rounding mode at all.

So the mode is a parameter, and the final rounding is computed on the bits:

- Intermediate arithmetic stays in round-to-nearest, as now. CORE-MATH's
  error bounds hold in every mode, so they hold there.
- The fast path ends with an approximation `h + l` and an error bound `e`.
  For mode M the result is `round_M(h + l)` when `round_M` of the two ends of
  `[h + l - e, h + l + e]` agree (rounding is monotone, so the exact value
  rounds the same); otherwise the accurate path runs. `round_M` of a
  double-double is an integer step on `h`'s bits: up or down by one ulp
  (`next_up`, `next_down`) according to the sign of the tail, with care at
  binade boundaries and exact ties. The bounds are computed conservatively,
  so an uncertain case falls through to the accurate path, never to a wrong
  result.
- The accurate path's last conversion, the exact cases, overflow and
  underflow results, and the sign of zero follow the C's mode-dependent
  branches, with the mode read from the parameter instead of `fegetround`.
- The round-to-nearest functions keep their names and speed; the mode is a
  const generic, so the nearest-mode code compiles to what it is now.

The C gets its mode-dependent results from the hardware: exp returns
`1.0 + x` for tiny `x` (the double after 1 when rounding up and `x > 0`),
`z * z` with `z = 0x1p1023` on overflow (infinity to nearest, DBL_MAX down
or toward zero), and `z * z` with `z = 0x1p-1022` on underflow. Each such
operation becomes an explicit helper built from round-to-nearest arithmetic:

- `round_sum(M, a, b)`: `s = a + b` and its exact error `e` (TwoSum, exact
  to nearest); then `s`, or `s` moved one ulp toward `e`'s sign when M asks
  for it (up for `e > 0` rounding up, down for `e < 0` rounding down, toward
  zero when `e` and `s` differ in sign).
- `round_product(M, a, b)`: the same with `e = fma(a, b, -s)`.
- `overflow(M, sign)` and `underflow(M, sign)`: infinity or the largest
  finite double, zero or the smallest subnormal, by mode and sign.

The C's rounding test `fh + (fl - eps) == fh + (fl + eps)` becomes the same
test with `round_sum`; CORE-MATH's error bounds cover the rounding of
`fl ± eps` in every mode, round-to-nearest included. With the mode a const
generic, `round_sum(Nearest, a, b)` compiles to `a + b`.

What exp showed (2026-12-08): round-to-nearest intermediates are enough for
the fast path, but not for the accurate path. With them, 8 hard inputs in
Upward and 3 in Downward and TowardZero (exp(x) within about 2^-107 of a
double) were mis-rounded, where the C was right. So an accurate path
emulates the C's directed arithmetic operation by operation: `round_sum`,
`round_product` and `round_fma` (a directed fused multiply-add, after Boldo
and Melquiond, through round-to-odd) in place of each `+`, `*` and `fma` of
the C. The fast path keeps round-to-nearest with its rounding test in the
mode. Each mode gets its own non-generic function, so `exp` (nearest)
compiles to the same instructions as before. The helpers require products
of at least 2^-969 in magnitude, which exp's accurate path satisfies;
each new function must check that of its own.

Correctly rounded results are unique, so the Rust in mode M must equal the C
run under `fesetround(M)`, bit for bit. The oracle builds the C with
`-frounding-math`, as upstream's Makefiles do (`$(ROUNDING_MATH)`), so that
GCC does not fold its arithmetic for round-to-nearest. The oracle runs the C in all four
modes, as upstream's own check (`support/check_worst_uni.c`) does against
MPFR.

A wrapper that reads the caller's hardware mode (MXCSR on x86-64, FPCR on
arm64; reading is sound) and dispatches is possible for C callers, but Rust
code calling it under a non-default mode would already be in undefined
behavior, so it is not the primary API.

### Exception status and errno

IEEE 754 defines five status flags (invalid, division by zero, overflow,
underflow, inexact), and the hardware keeps them. Rust does not expose them
reliably for the same reason as the mode: LLVM treats floating-point
operations as free of side effects, so it may delete, duplicate, speculate or
fold them, and the flags a function leaves behind can be missing or
spurious. errno is a C library convention (EDOM, ERANGE), not part of IEEE
754.

So each function can return its status explicitly, determined by its own
logic: inexact from the rounding decision, overflow and underflow from the
thresholds and the rounding of the result, invalid and division by zero from
the special cases. The oracle checks it against the C, whose flags upstream's
check compares with MPFR's (`fetestexcept` after `feclearexcept`, with the C
built so that the compiler keeps its flags). errno belongs in an optional C
ABI layer (`cr_exp` and so on) that sets it from the status, as the C does.

### Flags for C callers

The Rust API returns the status as a value, because Rust cannot promise what
the hardware flags hold after a Rust call. A C caller of the C ABI layer
expects what the C gives: `fetestexcept` after `cr_exp` shows exactly the
flags the C would raise, and `fesetround` selects the mode. The layer can
give both with a few instructions of inline assembly per call. LLVM treats
inline assembly as opaque, so it cannot drop or reorder it:

1. Read the floating-point control and status register (MXCSR on x86-64,
   FPCR and FPSR on aarch64). Its rounding mode selects the Rust function
   (`exp_with::<Upward>` and so on), and its flags are saved.
2. Pass the input out through that assembly, so the computation cannot move
   ahead of step 1. Compute the result and its status.
3. Pass the result and the status into a second assembly block, so the
   computation finishes first. That block writes the saved flags back, which
   drops any spurious flags the Rust code raised, and adds the status's
   flags. Then set errno from the status.

The check calls the layer from C and compares the result, `fetestexcept` and
errno with the C's, in all four modes. Ask ExNative whether it needs the
hardware flags or only the returned status before building the layer.

### Adding a function's modes and status

The oracle and the check are written once for every function of a registry, so
a function gets `NAME_with::<R>` (the four rounding modes) and
`NAME_status::<R>` (the result and the exception flags) with new files and one
line in each of two lists. Nothing else in the harness names the function.

Files to add:

1. `tests/support/NAME_status.txt`: the table of the flags IEEE 754 requires,
   written by hand from the standard and the function's mathematics, never
   taken from the C or the port. Its `#!` directives are the function's entry
   in the manifest (the header of `tests/support/exp_status.txt` explains
   them): `reaches` (letters of the flags the inputs must reach in every
   mode), `never` (letters of the flags the C must never raise; the table may
   not show them either), `min_random` (the least number of random inputs per
   mode) and `min_rows`. A function of two arguments has two BITS columns per
   row (`NAME x_bits y_bits NEAREST UPWARD DOWNWARD TOWARDZERO`). The arity
   itself comes from `tests/oracle/functions.txt`.
2. The controls: add to `tests/core-math/functions/NAME.sh` (it exists, with
   the function's older controls) in `controls_NAME`, using `control` and
   `unit_control` from `tests/core-math/lib.sh`. Test names are
   `modes::NAME::MODE_matches_core_math` (MODE is nearest, upward, downward or
   toward_zero), `exception_status::NAME::MODE_matches_core_math`,
   `exception_status::NAME::core_math_c_raises_the_flags_of_ieee_754_on_the_table`
   and, in the target `status_tables`, `NAME::matches_the_table_in_MODE_mode`.
   Copy exp's controls: a rounding decision made wrong in one directed mode,
   each flag decision made wrong, one row of the table made wrong (the port's
   test and the C's), the tiny range, the exact cases.
3. The code: `src/NAME/` with `NAME_with`, `NAME_status` and the exports in
   `src/lib.rs`.

One line in each shared list:

- `tests/support/functions.rs`: `NAME: One(NAME_with), One(NAME_status);`
  (`Two` for two arguments, `TryTwo(fallible, total)` for modes that can give
  up, `TryOne(f)` or `TryTwo(f)` for a status that returns `Result<(f64,
  Status), RoundingUnproven>`). Everything below follows from it: the four
  mode tests, the four status tests, the C against the table, the port against
  the table, and the required lines. `./bm --rounding` and `--status`
  (`benchmarks/math/run.sh`) and `examples/perf.rs` read the same line for the
  function's name, arity and modes (no list of them to edit; a function's
  benchmark domain is still its entry in `run.sh`'s `domain` table).
- `tests/oracle/functions.txt` and `tests/oracle/cases.rs` already hold every
  function (the arity, the worst cases, the inputs).

The check (`tests/core-math/verify.sh`) fails when a table has no registered
tests, when tests have no table, when a function in the registry is missing
from `functions.txt` or has no controls file, when a required line is
missing, has mismatches, has fewer random inputs than `min_random`, does not
reach a `reaches` flag or raises a `never` flag, when `NAME_with::<Nearest>`
and `NAME` differ in digest, and when the FMA and `libm::fma` runs differ in
any digest. A status that can give up is counted in `aborts=`: the C's
give-up is reported as unproven and the port must give up on exactly those
inputs (a port that answers there is a mismatch, except where MPFR is the
reference, which `status.rs` holds to MPFR's nearest result only in
round-to-nearest; a function whose table answers in directed modes extends
`compare_status`).

#### How the check reads test output

A test reports its results by printing a line (`oracle-compare ...`,
`oracle-table ...`, `mpfr-compare ...`) with `println!`, and the check greps
the log of the run for it. Write new lines the same way: a whole line starting
with its own first word, and grep for it with `^`. Nothing else is needed, and
a test must not write to a file or the standard output by any other path than
`println!`/`eprintln!` (a child process that inherits the standard output
bypasses the capture below; give it a pipe, as the oracle runner does).

The check runs the tests without `--nocapture`, with `--show-output` and
standard output and error in separate files (`run_tests`, `tests/core-math/lib.sh`).
libtest then captures each test's output, also from threads the test starts,
and prints it after the run from its main thread, which is the only writer of
its standard output. With `--nocapture`, libtest writes `test NAME ... ` and
then `ok` as two writes on its own thread while tests print whole lines from
theirs, so a line can land between them (`test x ... oracle-compare ...`,
then `ok` on a line of its own). Every `^oracle-compare` and every
`^test NAME \.\.\. ok$` or `... FAILED$` grep then missed it, at a rate that
varied with load (about 1 line in 1,200 on tiny tests, 3 failures in 360 runs
of the unit tests), and `./test` failed on a correct crate. Pass and fail are
read from the same whole `test NAME ... ok|FAILED` lines (and a control must
make the run exit with a failure as well).

`check_output_reading` (`tests/core-math/controls-general.sh`) holds this: a
synthetic log of the old interleaving, on which the greps must fail, and 20
runs of 601 tiny tests (`tests/core-math/interleave/tiny.rs`) with the flags of
`run_tests`, in which every printed line and every `ok` must be whole.

Lessons from exp, which each function must answer for itself:

- The rounding test of a fast path ends a double-double `fh + fl` with error
  at most `eps`. Use the helper that fits, never a copy: `round_pair` for a
  result known to lie in the middle of [1, 2) (exp), and `round_pair_scaled`
  (`src/rounding/scaled.rs`) for a result of any binade and sign (log, sin;
  its contract is in its documentation: `fh` normal with a normal half gap,
  an inner sum error of at most `eps / 4`). Both are two round-to-nearest
  sums of the result moved half a gap, and decline (`None`) where they cannot
  be sure; the caller then runs a slower exact test or the C's own, as log
  (`round_sum` of the C's two sums) and sin (a TwoSum) do. A rounding test
  other than the C's must be unit-tested against exact references, with
  controls that fail when each half of its answer check is removed.

- The helpers in `src/rounding.rs` require products of at least 2^-969 in
  magnitude. Show that the function's accurate path satisfies that, or handle
  the tiny range otherwise.
- exp's underflow rule (`|result| < 2^-1022`) is exact only because no exp
  result rounds to exactly 2^-1022. In general underflow is tininess after
  rounding to 53 bits with an unbounded exponent (CORE-MATH's convention), so
  a result of exactly +-2^-1022 reached from below, in a directed or nearest
  mode, may still be tiny. Prove that case cannot occur for the function, or
  decide it from the accurate value.
- Inexact must be exactly the C's: where the function has exact cases
  (log(1) = 0, sin(+-0), pow's exact powers) it must not raise it.
- The plain function (`log`, `sin`, `pow`) must keep its machine code: show it
  by disassembly at x86-64-v3 before and after. The `try_` exports stay
  exactly `try_atan2` and `try_pow` (a downstream consumer forbids new `try_`
  names), and an unused variant must add nothing to a downstream binary.
- A new table goes through the table generator (`tools/tables`, `generate
  --new`), or is exempted with a reason in `tools/tables/manifest/exempt.lua`.
What pow added (the registry shapes `Two(pow_with)` and `TryTwo(pow_status)`
worked as they are, with no change to the harness; there is no `try_pow_with`
because of the consumer's rule):

- Write the body once for the mode and for a recorder of flags (`pow_in<R,
  F: Flags>`, `()` records nothing), guard every flag computation with
  `if F::ON { .. }` so that it is gone from MIR, not only from LLVM, and keep
  the plain function's own copy of the body when that is what makes its machine
  code the same: a generic body that is `Nearest` and `()` changed the register
  allocation and the layout of the special cases, even though the IR agreed in
  size. `pow_with` and `pow_status` reach only non-generic `#[inline(never)]`
  functions, one per mode: a generic public function that inlines the body
  exports every function the body calls (they become `.globl` and called
  through the GOT in `pow` itself).
- Where CORE-MATH's C is wrong, the port is right (the policy of atan2's table
  of known inputs): the result is the correctly rounded one and the flags are
  IEEE 754's (`Status`), whatever the C does. Do not model the C's quirks; write
  the IEEE flags (inexact for every result that is not exact, overflow and
  underflow where the unbounded-exponent rounding is out of range) and let the
  oracle list where the C differs. A test-only MPFR program (`tests/mpfr/NAME.c`,
  results and flags per mode, `tests/mpfr/pow.c` is the pattern, built by
  `tests/core-math/oracle-build.sh` as `CORE_MATH_ADJUDICATOR_NAME`) then adjudicates
  each input where the port and the C differ (`tests/oracle/adjudicate.rs`):
  accepted only if MPFR gives the port's result and flags and not the C's; the
  accepted ones are counted by class on the comparison's line (`c_wrong_result`,
  `c_wrong_flags`, `c_extra_FLAG`, `c_missing_FLAG`) and must equal
  `tests/oracle/deviations.txt`, which `tests/core-math/verify.sh` checks again
  on the log. A table row where the C differs is listed in the table
  (`#! c_differs ROW MODE...`, with the results the row requires in
  `#! value ROW N U D Z` where the result is what is wrong): the C-against-table
  check requires the C to differ in exactly those modes. List each class in
  `docs/plan_context/NAME-upstream-report.md`, with a reproducer and the line of
  the C, and check that the report's patch removes every difference (build the
  oracle from the patched C: the counts must all be zero).
- A conversion of an exact integer significand to a double, and a scaling by
  a power of two, are rounded once from the integer (`round_scaled` in
  `src/rounding/scale.rs`), flags included (inexact, tininess after rounding,
  overflow), so that the subnormal range and a result of exactly 2^-1022 from
  below need no case of their own.

What atan2 added (`Two(atan2_with)`, `TryTwo(atan2_status)`: pow's shapes, no `try_atan2_with`):

- The C's own rounded quotient `y / x` is part of the exceptional cases. A
  quotient in the mode is the quotient to nearest and the sign of its error
  (`src/atan2/quotient.rs`, from one fused multiply-add each way and `directed`),
  tested against exact integer division. An operation whose rounding matters
  only to the low bits of an approximation (the first guess of 1/a) still has
  to be the mode's where a give-up reports those bits: a unit test compares the
  port's closest results with the C run to completion, in each mode.
- A conversion that rounds twice (a fused multiply-add to an integer, then a
  product that rounds for a subnormal result) needs both in the mode;
  testing the conversion against exact integer rounding over the whole
  exponent range, subnormal, underflow and overflow included, finds a missing one.
- The give-up in a directed mode can be a double off the correct rounding:
  the conversion cannot tell which side of a double the exact value is on. The
  oracle's MPFR reference is read from the column of the mode (the program
  prints the result and the flags of each mode), and a test of the reader
  stands for the inputs the C gives up on that the comparison does not have.
- Underflow of a result of exactly 2^-1022 from below is decided exactly, in
  integers, from the quotient (the angle is just under it), for each mode's
  threshold; the oracle's inputs carry windows around those thresholds.

### The oracle, per format

- binary16 and bfloat16 have 65,536 inputs: every function is checked
  exhaustively in all four modes in `./test`. For each registered binary16 function,
  `tests/oracle16` compares the port and C against MPFR, including flags.
  `binary16.md` has the design, the evidence and the recipe for the other
  functions, and what bfloat16 will need.
- binary32 univariate functions can be checked exhaustively (2^32 inputs per
  mode) in a long campaign outside `./test`, which keeps worst cases, special
  values and random inputs, as for binary64. This is built, for `expf`, `logf`
  and `sinf`: `tools/exhaustive32/run.sh` and the oracle of `tests/oracle32`;
  `binary32.md` has the design and the recipe for the other functions.
- binary128 and binary80 follow the binary64 pattern.

### Types

- `f64` and `f32` are stable Rust types.
- `f16` and `f128` are primitive types on the pinned nightly toolchain,
  behind feature gates. The owner chose them (2026-12-08) over raw bits.
  They sit behind optional cargo features (`f16`, `f128`) that turn the
  gates on, so the rest of the crate still builds on stable Rust; once Rust
  stabilizes the types, the features stop needing nightly. The `f16` feature
  exists (`Cargo.toml`; the binary16 functions and their tests need it, and
  the check builds and tests the crate with and without it).
- bfloat16 and binary80 have no Rust type: a newtype over their bits
  (`u16`; a 64-bit significand and a 16-bit sign and exponent). The C's
  binary80 code computes in x87 `long double`, so its port needs exact 80-bit
  arithmetic in software, which makes binary80 the hardest format.

## Order

1. Rounding modes and exception status: design, then exp, log, sin and pow
   with the oracle in four modes.
2. The 21 remaining binary64 functions, with both.
3. Modes and status for the other 16 ported binary64 functions.
4. binary32.
5. binary16 and bfloat16 (exhaustive).
6. binary128.
7. binary80.

The bar for each function is the binary64 one: bit-identical to the C on its
worst cases, special values and random inputs (or exhaustively), the
controls, and at most 10% slower than the C.

## Effort

From ExNative's transcripts and history (times EST, 2026-12-07), four
subagents ported the first 20 functions one after another, each bit-identical
to the C with its controls:

| Subagent | Time | Work |
| --- | --- | --- |
| 1 | 18:26-19:11 (45 min) | atan, log2, exp; the oracle harness, the Nix check, the controls, the README |
| 2 | 19:11-20:11 (60 min) | atan2 (the two-argument harness), sinh, cosh, tanh, atanh, asinh, acosh |
| 3 | 20:04-20:40 (36 min) | log, log10, erf, erfc |
| 4 | 20:41-21:34 (53 min) | sin, cos, tan, pow |

acos and asin were done before subagent 2. That is about 3.2 agent-hours
for 20 functions and 43,332 lines (much of it tables): 9 minutes a function
for the medium ones, 13 for sin, cos, tan and pow.

At those rates the 173 remaining functions are roughly:

- binary64, 21: 3 to 4 agent-hours;
- binary32, 42: 4 to 6 (shorter C than binary64);
- binary16 and bfloat16, 86: 5 to 7 (small functions);
- binary128, 16: 4 to 7 (multi-word arithmetic throughout);
- binary80, 8: 4 to 6, including the exact 80-bit software arithmetic the
  C gets from the x87 unit.

That is 20 to 30 agent-hours of translation, and the formats are
independent, so four subagents in parallel bring it to about a working day.
On top of it:

- the foundations (rounding modes, exception status, the oracle per format):
  a few agent-hours, before the parallel work starts;
- modes and status in each function: perhaps a third more per function;
- qualification and performance: the first 20 took most of a day after
  their translation (typed errors, the benchmark, closing gaps that the 10%
  bar now makes optional), and every `./test` takes about 20 minutes of
  machine time.

So about 40 to 60 agent-hours in all, two to four days of wall time with
parallel subagents. The foundations come first; then the main thread
reviews, runs the four-mode oracle and holds the performance bar while
subagents translate by format.
