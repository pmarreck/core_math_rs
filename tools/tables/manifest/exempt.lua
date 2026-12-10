-- The table constants of src that are not generated from the C, each with
-- the reason. A table constant that is neither in a manifest entry nor here
-- fails ./test.
return {
  exempt = {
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
      file = "src/rounding/exact_fma/tests.rs",
      names = { "MODES" },
      reason = "the rounding modes a test loops over; not a table of the C.",
    },
    {
      file = "src/status.rs",
      names = { "NAMES" },
      reason = "the names of the five exception flags, which Debug prints; not a table of the C.",
    },
  },
}
