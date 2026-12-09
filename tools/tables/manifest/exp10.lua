-- The tables of cr_exp10.
return {
  c = "exp10/exp10.c",
  tables = {
    { rust = "src/exp10/tables.rs", name = "T0", array = "t0", kind = "f64" },
    { rust = "src/exp10/tables.rs", name = "T1", array = "t1", kind = "f64" },
  },
}
