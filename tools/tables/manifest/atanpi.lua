-- The tables of cr_atanpi, including the arrays written inside its functions.
return {
  c = "atanpi/atanpi.c",
  tables = {
    { rust = "src/atanpi/tables.rs", name = "A", array = "A", kind = "f64" },
    { rust = "src/atanpi/tables.rs", name = "C", array = "c", kind = "u16" },
    { rust = "src/atanpi/exceptions.rs", name = "TINY_EXCEPTIONS", array = "exceptions", nth = 1, kind = "f64" },
    { rust = "src/atanpi/exceptions.rs", name = "EXCEPTIONS", array = "exceptions", nth = 2, kind = "f64" },
    { rust = "src/atanpi/refine.rs", name = "CH", array = "ch", nth = 1, kind = "f64", vis = "" },
    { rust = "src/atanpi/refine.rs", name = "CL", array = "cl", nth = 1, kind = "f64", vis = "" },
    { rust = "src/atanpi/mod.rs", name = "CH_FAST", array = "ch", nth = 2, kind = "f64", vis = "" },
    { rust = "src/atanpi/mod.rs", name = "CH2", array = "ch2", nth = 1, kind = "f64", vis = "" },
  },
}
