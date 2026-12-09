-- The coefficient tables written inside the functions of cr_acos.
return {
  tables = {
    { c = "acos/acos.c", rust = "src/acos/mod.rs", name = "OFF", array = "off", kind = "f64", vis = "" },
    { c = "acos/acos.c", rust = "src/acos/refine.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "acos/acos.c", rust = "src/acos/refine.rs", name = "CT", array = "ct", kind = "f64", vis = "" },
  },
}
