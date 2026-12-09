-- The tables written inside the functions of cr_expm1 and of its accurate path.
return {
  tables = {
    { c = "expm1/expm1.c", rust = "src/expm1/mod.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "expm1/expm1.c", rust = "src/expm1/mod.rs", name = "CH", array = "ch", nth = 3, kind = "f64", vis = "" },
    { c = "expm1/expm1.c", rust = "src/expm1/accurate.rs", name = "CL", array = "cl", kind = "f64", vis = "" },
    { c = "expm1/expm1.c", rust = "src/expm1/accurate.rs", name = "CH_SMALL", array = "ch", nth = 1, kind = "f64", vis = "" },
    { c = "expm1/expm1.c", rust = "src/expm1/accurate.rs", name = "CH_LARGE", array = "ch", nth = 2, kind = "f64", vis = "" },
    { c = "expm1/expm1.c", rust = "src/expm1/accurate.rs", name = "S2", array = "s2", kind = "u64" },
  },
}
