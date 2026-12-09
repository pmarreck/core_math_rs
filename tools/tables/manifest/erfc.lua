-- The tables of cr_erfc.
return {
  c = "erfc/erfc.c",
  tables = {
    { rust = "src/erfc/tables_c.rs", name = "C", array = "C", kind = "f64", split = 24 },
    { rust = "src/erfc/tables_c2.rs", name = "C2", array = "C2", kind = "f64", split = 12 },
    { rust = "src/erfc/tables_t1.rs", name = "T1", array = "T1", kind = "f64" },
    { rust = "src/erfc/tables_t2.rs", name = "T2", array = "T2", kind = "f64" },
    { rust = "src/erfc/tables_t.rs", name = "T", array = "T", kind = "f64" },
    { rust = "src/erfc/tables_tacc.rs", name = "TACC", array = "Tacc", kind = "f64" },
    { rust = "src/erfc/tables_exceptions_asympt.rs", name = "EXCEPTIONS_ASYMPT", array = "exceptions", nth = 1, kind = "f64" },
    { rust = "src/erfc/tables_exceptions_negative.rs", name = "EXCEPTIONS_NEGATIVE", array = "exceptions", nth = 2, kind = "f64" },
    { rust = "src/erfc/tables_exceptions_positive.rs", name = "EXCEPTIONS_POSITIVE", array = "exceptions", nth = 3, kind = "f64" },
    { rust = "src/erfc/exp_accurate.rs", name = "E2", array = "E2", kind = "f64", vis = "" },
    { rust = "src/erfc/pow.rs", name = "Q_1", array = "Q_1", kind = "f64", vis = "" },
  },
}
