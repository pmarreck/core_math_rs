-- The tables of cr_acospi.
return {
  c = "acospi/acospi.c",
  tables = {
    { rust = "src/acospi/tables_t.rs", name = "T", array = "T", kind = "f64", split = 40 },
    { rust = "src/acospi/tables_err.rs", name = "ERR", array = "Err", kind = "f64" },
    { rust = "src/acospi/tables_t2.rs", name = "T2", array = "T2", kind = "f64", split = 20 },
    { rust = "src/acospi/tables_exceptions.rs", name = "EXCEPTIONS", array = "exceptions", nth = 1, kind = "f64", split = 60 },
    { rust = "src/acospi/tables_exceptions_rnd.rs", name = "EXCEPTIONS_RND", array = "exceptions_rnd", nth = 1, kind = "int:i8" },
  },
}
