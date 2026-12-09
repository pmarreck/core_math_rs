-- The coefficient tables written inside the functions of cr_cos.
return {
  tables = {
    { c = "cos/cos.c", rust = "src/cos/accurate.rs", name = "SGN", array = "Sgn", kind = "f64", vis = "" },
    { c = "cos/cos.c", rust = "src/cos/accurate.rs", name = "LOW", array = "Low", kind = "f64", vis = "" },
  },
}
