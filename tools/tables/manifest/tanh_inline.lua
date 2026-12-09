-- The coefficient tables written inside the functions of cr_tanh.
return {
  tables = {
    { c = "tanh/tanh.c", rust = "src/tanh/mod.rs", name = "CH", array = "ch", nth = 3, kind = "f64", vis = "" },
    { c = "tanh/tanh.c", rust = "src/tanh/mod.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "tanh/tanh.c", rust = "src/tanh/accurate.rs", name = "CH", array = "ch", kind = "f64", vis = "" },
    { c = "tanh/tanh.c", rust = "src/tanh/accurate.rs", name = "CH", occurrence = 2, array = "ch", nth = 2, kind = "f64", vis = "" },
    { c = "tanh/tanh.c", rust = "src/tanh/accurate.rs", name = "CL", array = "cl", kind = "f64", vis = "" },
  },
}
