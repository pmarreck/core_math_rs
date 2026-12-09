-- The tables of cr_sinh.
return {
  c = "sinh/sinh.c",
  tables = {
    { rust = "src/sinh/tables.rs", name = "T0", array = "t0", kind = "f64" },
    { rust = "src/sinh/tables.rs", name = "T1", array = "t1", kind = "f64" },
    { rust = "src/sinh/accurate_tables.rs", name = "DB", array = "db", kind = "f64" },
  },
}
