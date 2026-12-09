-- The coefficient tables written inside the functions of cr_asin.
return {
  tables = {
    { c = "asin/asin.c", rust = "src/asin/mod.rs", name = "OFF", array = "off", kind = "f64", vis = "" },
    { c = "asin/asin.c", rust = "src/asin/refine.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "asin/asin.c", rust = "src/asin/refine.rs", name = "CT", array = "ct", kind = "f64", vis = "" },
  },
}
