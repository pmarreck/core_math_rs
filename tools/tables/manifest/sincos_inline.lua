-- The coefficient tables written inside the functions of cr_sincos.
return {
  tables = {
    { c = "sincos/sincos.c", rust = "src/sincos/accurate.rs", name = "SGN", array = "Sgn", kind = "f64", vis = "" },
    { c = "sincos/sincos.c", rust = "src/sincos/accurate.rs", name = "LOW", array = "Low", kind = "f64", vis = "" },
    { c = "sincos/sincos.c", rust = "src/sincos/accurate.rs", name = "C", array = "c", kind = "f64", vis = "" },
  },
}
