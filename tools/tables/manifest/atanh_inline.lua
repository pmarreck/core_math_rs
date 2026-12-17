-- The coefficient tables written inside the functions of cr_atanh.
return {
  tables = {
    { c = "atanh/atanh.c", rust = "src/atanh/refine.rs", name = "CH", array = "ch", kind = "f64", vis = "" },
    { c = "atanh/atanh.c", rust = "src/atanh/refine.rs", name = "CL", array = "cl", kind = "f64", vis = "" },
    { c = "atanh/atanh.c", rust = "src/atanh/refine.rs", name = "CH", occurrence = 2, array = "ch", nth = 2, kind = "f64", vis = "" },
    { c = "atanh/atanh.c", rust = "src/atanh/refine.rs", name = "CL", occurrence = 2, array = "cl", nth = 2, kind = "f64", vis = "" },
    { c = "atanh/atanh.c", rust = "src/atanh/mod.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "atanh/atanh.c", rust = "src/atanh/fast.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "atanh/atanh.c", rust = "src/atanh/mod.rs", name = "C", occurrence = 2, array = "c", nth = 2, kind = "f64", vis = "" },
    { c = "atanh/atanh.c", rust = "src/atanh/fast.rs", name = "C", occurrence = 2, array = "c", nth = 2, kind = "f64", vis = "" },
  },
}
