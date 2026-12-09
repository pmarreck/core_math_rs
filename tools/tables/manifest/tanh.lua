-- The tables of cr_tanh.
return {
  c = "tanh/tanh.c",
  tables = {
    { rust = "src/tanh/tables.rs", name = "T0", array = "t0", kind = "f64" },
    { rust = "src/tanh/tables.rs", name = "T1", array = "t1", kind = "f64" },
    { rust = "src/tanh/accurate_tables.rs", name = "DB", array = "db", kind = "f64" },
  },
}
