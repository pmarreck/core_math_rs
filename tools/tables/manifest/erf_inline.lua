-- The coefficient tables written inside the functions of cr_erf.
return {
  tables = {
    { c = "erf/erf.c", rust = "src/erf/mod.rs", name = "C0", array = "c0", kind = "f64", vis = "" },
    { c = "erf/erf.c", rust = "src/erf/accurate.rs", name = "P", array = "p", kind = "f64", vis = "" },
    { c = "erf/erf.c", rust = "src/erf/accurate.rs", name = "EXCEPTIONS", array = "exceptions", nth = 2, kind = "f64", vis = "" },
  },
}
