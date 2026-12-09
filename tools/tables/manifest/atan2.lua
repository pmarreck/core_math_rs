-- The tables of cr_atan2. The table of known inputs (src/atan2/known.rs)
-- comes from MPFR, not from the C; see manifest/exempt.lua.
return {
  c = "atan2/atan2.c",
  tables = {
    { rust = "src/atan2/refine_tables.rs", name = "P", array = "P", kind = "tint" },
    { rust = "src/atan2/refine_tables.rs", name = "Q", array = "Q", kind = "tint" },
    { rust = "src/atan2/tables.rs", name = "T2", array = "T2", kind = "f64" },
    { rust = "src/atan2/tables.rs", name = "F2", array = "f2", kind = "f64" },
    { rust = "src/atan2/tables.rs", name = "O", array = "O", kind = "f64" },
  },
}
