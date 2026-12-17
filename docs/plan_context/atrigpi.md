# atanpi, asinpi, acospi and atan2pi

The port of CORE-MATH's binary64 `atanpi`, `asinpi`, `acospi` and `atan2pi`,
each with the four rounding modes (`NAME_with::<R>`) and the exception status
(`NAME_status::<R>`). The status of what was shown, and by what, is below;
anything not backed by a run is labeled "argued, not shown".

## What the oracle showed

The oracle compares the port with the C bit for bit (result and flags) in each
mode on the rows of its input set: the C's worst-case file, special values, the
extras of `tests/oracle/extras/invpi.rs` and 12 million random rows per kind.
The rows are not deduplicated. See the commit messages for the digests and the
row counts per function and mode. Every difference is adjudicated by MPFR
(`tests/mpfr/invpi.c`).

## Where the port is not the C

- `asinpi`: for the arguments of the C's generic exceptional case, the C returns
  a result MPFR contradicts; the port returns MPFR's (see
  `asinpi-upstream-report.md`).
- `atan2pi`: the C's underflow flag differs from MPFR's on some inputs; the port
  raises MPFR's (see `atan2pi-upstream-report.md`).

## Directed-mode rounding that is not the C's own operation, emulated exactly

Per the owner's rule these need a machine-checked proof before they merge. They
are listed here with what backs them today, which is oracle runs only (no proof,
no SMT run): the port equals the C on every row of the input set in every mode,
and the unit tests named below.

- `decide_pi`, `decide_exact` (`src/atanpi/mod.rs`): the decision of a directed
  mode from a double-double `fh + fl` and an error bound, with a threshold of
  2^-100 between the existing `decide` and an exact TwoSum split. Used by
  `atanpi`, `acospi` and `atan2pi`.
- `settled`, and the strategy of running an accurate path first in
  round-to-nearest and redoing it with emulated arithmetic only when `settled`
  does not hold (`src/atanpi/refine.rs`, `src/acospi/accurate.rs`). Backed by
  unit tests that measure how far the pair moves (2^-101.4 for `atanpi`, 2^-101.8
  for `acospi`; random sampling, not a bound), against a threshold of 2^-80.
- `nudge`, `magnitude_tail`, `pi_scaled`, `scaled_sum` (`src/atanpi/small.rs`):
  the results for tiny arguments, whose products are below the helpers' 2^-969.
  Unit tests compare `scaled_sum` and `nudge` with exact computations on
  sampled inputs.
- `tint_tod` of `atan2pi` (`src/atan2pi/tint.rs`): its last fused multiply-add is
  `round_fma` in the mode; for subnormal results the value is then rounded to
  the subnormal grid with `ceil`, `floor` or `trunc` of the mode (`tiny_product`
  for the results below the least subnormal). That rounding is not an operation
  of the C.
- `asinpi` (`src/asinpi/small.rs`): `generic_exception` rounds exactly with
  integer arithmetic where the C rounds twice.

## Give-up

The sources of `atanpi`, `asinpi` and `acospi` contain no `exit` (checked with
`grep`). That of `atan2pi` has one, in `tint_tod`. The oracle met no give-up on
any row of the input set (`aborts=0`); whether some other input reaches it is
not known. `atan2pi_status` returns `Result<(f64, Status), RoundingUnproven>`.

## Tooling changes

- The table generator reads macro array dimensions, `~0ull>>1`, hex-float
  literals longer than 64 bits (rounded to nearest-even with a sticky bit; all
  25,631 literals of the acospi tables were compared with gcc, 0 differed) and
  emits `u128_words`.
- `tests/oracle/functions.txt` accepts a third field `inexact` that builds that
  function's C with `-DCORE_MATH_CHECK_INEXACT` (the C of `asinpi` is integer
  arithmetic and raises no inexact flag otherwise).
- `tools/acospi_exception_args.lua` prints the exception arguments of acospi.c
  for the oracle's extras.
