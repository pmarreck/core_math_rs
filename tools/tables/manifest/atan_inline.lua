-- The coefficient tables written inside the functions of cr_atan.
return {
  tables = {
    { c = "atan/atan.c", rust = "src/atan/mod.rs", name = "CH", array = "ch", nth = 2, kind = "f64", vis = "" },
    { c = "atan/atan.c", rust = "src/atan/mod.rs", name = "CH2", array = "ch2", kind = "f64", vis = "" },
    { c = "atan/atan.c", rust = "src/atan/refine.rs", name = "CH", array = "ch", kind = "f64", vis = "" },
    { c = "atan/atan.c", rust = "src/atan/refine.rs", name = "CL", array = "cl", kind = "f64", vis = "" },
  },
}
