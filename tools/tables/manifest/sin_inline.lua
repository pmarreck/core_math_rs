-- The coefficient tables written inside the functions of cr_sin.
return {
  tables = {
    { c = "sin/sin.c", rust = "src/sin/accurate.rs", name = "SGN", array = "Sgn", kind = "f64", vis = "" },
    { c = "sin/sin.c", rust = "src/sin/accurate.rs", name = "LOW", array = "Low", kind = "f64", vis = "" },
    { c = "sin/sin.c", rust = "src/sin/accurate.rs", name = "C", array = "c", kind = "f64", vis = "" },
  },
}
