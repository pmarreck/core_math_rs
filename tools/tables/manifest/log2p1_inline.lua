-- The coefficient tables written inside the functions of cr_log2p1 (the two of cr_log_fast).
return {
  tables = {
    { c = "log2p1/log2p1.c", rust = "src/log2p1/mod.rs", name = "CY", array = "cy", kind = "f64", vis = "" },
    { c = "log2p1/log2p1.c", rust = "src/log2p1/mod.rs", name = "CM", array = "cm", kind = "int:u64", vis = "" },
  },
}
