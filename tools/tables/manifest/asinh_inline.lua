-- The coefficient tables written inside the functions of cr_asinh.
return {
  tables = {
    { c = "asinh/asinh.c", rust = "src/asinh/mod.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/fast.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/mod.rs", name = "CL", array = "cl", nth = 2, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/fast.rs", name = "CL", array = "cl", nth = 2, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/mod.rs", name = "CL", occurrence = 2, array = "cl", nth = 3, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/fast.rs", name = "CL", occurrence = 2, array = "cl", nth = 3, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/mod.rs", name = "CL", occurrence = 3, array = "cl", nth = 4, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/fast.rs", name = "CL", occurrence = 3, array = "cl", nth = 4, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/mod.rs", name = "CL", occurrence = 4, array = "cl", nth = 5, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/fast.rs", name = "CL", occurrence = 4, array = "cl", nth = 5, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/refine.rs", name = "CH", array = "ch", kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/refine.rs", name = "CL", array = "cl", kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/refine.rs", name = "CH", occurrence = 2, array = "ch", nth = 2, kind = "f64", vis = "" },
    { c = "asinh/asinh.c", rust = "src/asinh/refine.rs", name = "CL", occurrence = 2, array = "cl", nth = 6, kind = "f64", vis = "" },
  },
}
