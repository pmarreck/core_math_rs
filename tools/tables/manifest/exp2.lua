-- The tables of cr_exp2.
return {
  c = "exp2/exp2.c",
  tables = {
    { rust = "src/exp2/tables.rs", name = "T0", array = "t0", kind = "f64" },
    { rust = "src/exp2/tables.rs", name = "T1", array = "t1", kind = "f64" },
  },
}
