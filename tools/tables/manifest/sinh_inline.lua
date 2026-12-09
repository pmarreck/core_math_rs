-- The coefficient tables written inside the functions of cr_sinh.
return {
  tables = {
    { c = "sinh/sinh.c", rust = "src/sinh/accurate.rs", name = "CH", array = "ch", kind = "f64", vis = "" },
    { c = "sinh/sinh.c", rust = "src/sinh/accurate.rs", name = "CH", occurrence = 2, array = "ch", nth = 2, kind = "f64", vis = "" },
    { c = "sinh/sinh.c", rust = "src/sinh/mod.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "sinh/sinh.c", rust = "src/sinh/mod.rs", name = "CH", array = "ch", nth = 3, kind = "f64", vis = "" },
  },
}
