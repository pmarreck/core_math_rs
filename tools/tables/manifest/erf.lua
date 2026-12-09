-- The tables of cr_erf.
return {
  c = "erf/erf.c",
  tables = {
    { rust = "src/erf/tables_c.rs", name = "C", array = "C", kind = "f64", split = 24 },
    { rust = "src/erf/tables_c2.rs", name = "C2", array = "C2", kind = "f64", split = 12 },
    { rust = "src/erf/tables_exceptions.rs", name = "EXCEPTIONS", array = "exceptions", nth = 1, kind = "f64", split = 86 },
  },
}
