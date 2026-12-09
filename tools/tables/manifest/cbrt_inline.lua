-- The coefficient tables written inside the functions of cr_cbrt.
return {
  tables = {
    { c = "cbrt/cbrt.c", rust = "src/cbrt/mod.rs", name = "ESCALE", array = "escale", kind = "f64", vis = "" },
    { c = "cbrt/cbrt.c", rust = "src/cbrt/mod.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "cbrt/cbrt.c", rust = "src/cbrt/mod.rs", name = "RSC", array = "rsc", kind = "f64", vis = "" },
    { c = "cbrt/cbrt.c", rust = "src/cbrt/mod.rs", name = "OFF", array = "off", kind = "f64", vis = "" },
    { c = "cbrt/cbrt.c", rust = "src/cbrt/mod.rs", name = "WLIST", array = "wlist", kind = "f64", vis = "" },
  },
}
