-- The table constants of src that are not generated from the C, each with
-- the reason. A table constant that is neither in a manifest entry nor here
-- fails ./test.
return {
  exempt = {
    {
      file = "src/sinf/mod.rs",
      names = { "DATABASE" },
      reason = "the four hard cases of as_sinf_database (`st` of the C): each an argument with the two floats "
        .. "(high and low part) of its result, which no kind of the generator reads (a struct of three floats); "
        .. "the oracle reaches the cases of the first two arguments and the unit tests all four.",
    },
    {
      file = "src/atan2/known.rs",
      names = { "KNOWN", "MODES" },
      reason = "KNOWN holds the inputs on which CORE-MATH's atan2 gives up, with results computed by MPFR "
        .. "(tests/mpfr/atan2.c): they are not in the C. MODES lists the rounding modes of a loop.",
    },
    {
      file = "src/atan/mod.rs",
      names = { "C64" },
      reason = "computed by constant code from the generated table C (src/atan/tables.rs), "
        .. "rotated so that a mask indexes it; it holds no value of its own.",
    },
    {
      file = "src/lgamma/accurate.rs",
      names = { "ROOTS" },
      reason = "the chain of if-tests of as_lgamma_accurate (lgamma.c lines 366-745) written as data: the numeric "
        .. "literals of its conditions (bound, interval, scale, polynomial split) beside references to the generated "
        .. "tables of each expansion; it is not an array of the C, and the oracle takes every branch of it.",
    },
    {
      file = "src/atanpi/mod.rs",
      names = { "C64" },
      reason = "computed by constant code from the generated table C (src/atanpi/tables.rs), "
        .. "rotated so that a mask indexes it; it holds no value of its own.",
    },
    {
      file = "src/log1p/refine/tests.rs",
      names = { "C_DIGESTS" },
      reason = "digests of the C's own computation under fesetround (`.evidence`-style harness patched from "
        .. "log1p.c, see the test); not values of a table of the C.",
    },
    {
      file = "src/cbrt/exact/tests.rs",
      names = { "C_DIGESTS", "C_DIGESTS_FORCED" },
      reason = "digests of the C's own computation under fesetround (cbrt.c patched to record y1 and dy, see "
        .. "the test); not values of a table of the C.",
    },
    {
      file = "src/rounding/exact_fma/tests.rs",
      names = { "MODES" },
      reason = "the rounding modes a test loops over; not a table of the C.",
    },
    {
      file = "src/rounding/step.rs",
      names = { "CONDITIONS" },
      reason = "the four pairs of the up and down conditions the step tests loop over; not a table of the C.",
    },
    {
      file = "src/status.rs",
      names = { "NAMES" },
      reason = "the names of the five exception flags, which Debug prints; not a table of the C.",
    },
  },
}
