-- The tables of cr_cosh.
return {
  c = "cosh/cosh.c",
  tables = {
    { rust = "src/cosh/tables.rs", name = "T0", array = "t0", kind = "f64" },
    { rust = "src/cosh/tables.rs", name = "T1", array = "t1", kind = "f64" },
    { rust = "src/cosh/accurate_tables.rs", name = "DB", array = "db", kind = "f64" },
  },
}
