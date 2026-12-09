-- The tables of cr_expm1.
return {
  c = "expm1/expm1.c",
  tables = {
    { rust = "src/expm1/tables.rs", name = "T0", array = "t0", kind = "f64" },
    { rust = "src/expm1/tables.rs", name = "T1", array = "t1", kind = "f64" },
    { rust = "src/expm1/tables.rs", name = "TZ", array = "tz", kind = "f64" },
    { rust = "src/expm1/accurate.rs", name = "DB", array = "db", kind = "u64_of_f64" },
  },
}
