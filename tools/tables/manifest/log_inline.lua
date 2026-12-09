-- The coefficient tables written inside the functions of cr_log.
return {
  tables = {
    { c = "log/log.c", rust = "src/log/mod.rs", name = "CY", array = "cy", kind = "f64", vis = "" },
    { c = "log/log.c", rust = "src/log/mod.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "log/log.c", rust = "src/log/mod.rs", name = "CM", array = "cm", kind = "int:u64", vis = "" },
  },
}
