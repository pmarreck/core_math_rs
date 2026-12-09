-- The tables of cr_exp.
return {
  c = "exp/exp.c",
  tables = {
    { rust = "src/exp/tables.rs", name = "T0", array = "t0", kind = "f64" },
    { rust = "src/exp/tables.rs", name = "T1", array = "t1", kind = "f64" },
    { rust = "src/exp/accurate.rs", name = "DB", array = "db", kind = "f64" },
  },
}
