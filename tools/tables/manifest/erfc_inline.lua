-- The coefficient tables written inside the functions of cr_erfc.
return {
  tables = {
    { c = "erfc/erfc.c", rust = "src/erfc/asympt.rs", name = "THRESHOLD", array = "threshold", kind = "f64", vis = "" },
    { c = "erfc/erfc.c", rust = "src/erfc/asympt_accurate.rs", name = "THRESHOLD", array = "threshold", nth = 2, kind = "f64", vis = "" },
    { c = "erfc/erfc.c", rust = "src/erfc/erf.rs", name = "C0", array = "c0", kind = "f64", vis = "" },
    { c = "erfc/erfc.c", rust = "src/erfc/erf.rs", name = "P", array = "p", kind = "f64", vis = "" },
  },
}
