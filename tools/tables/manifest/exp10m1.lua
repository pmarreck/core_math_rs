-- The tables of cr_exp10m1, and its three tables of exceptional cases (declared in the functions of the C).
return {
  c = "exp10m1/exp10m1.c",
  tables = {
    { rust = "src/exp10m1/tables.rs", name = "Q_1", array = "Q_1", kind = "f64" },
    { rust = "src/exp10m1/tables.rs", name = "T1", array = "T1", kind = "f64" },
    { rust = "src/exp10m1/tables.rs", name = "T2", array = "T2", kind = "f64" },
    { rust = "src/exp10m1/tables.rs", name = "Q_2", array = "Q_2", kind = "f64" },
    { rust = "src/exp10m1/tables.rs", name = "P", array = "P", kind = "f64" },
    { rust = "src/exp10m1/tables.rs", name = "Q", array = "Q", kind = "f64" },
    { rust = "src/exp10m1/tables_exceptions_tiny.rs", name = "EXCEPTIONS_TINY", array = "exceptions", nth = 1, kind = "f64", split = 73 },
    { rust = "src/exp10m1/tables_exceptions.rs", name = "EXCEPTIONS", array = "exceptions", nth = 2, kind = "f64" },
    { rust = "src/exp10m1/tables_exceptions_small.rs", name = "EXCEPTIONS_SMALL", array = "exceptions", nth = 3, kind = "f64" },
  },
}
