-- The coefficient tables written inside the functions of cr_log10p1 (the two of cr_log_fast).
return {
  tables = {
    { c = "log10p1/log10p1.c", rust = "src/log10p1/mod.rs", name = "CY", array = "cy", kind = "f64", vis = "" },
    { c = "log10p1/log10p1.c", rust = "src/log10p1/mod.rs", name = "CM", array = "cm", kind = "int:u64", vis = "" },
  },
}
