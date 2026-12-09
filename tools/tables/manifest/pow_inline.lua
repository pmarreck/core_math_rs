-- The coefficient tables written inside the functions of cr_pow.
return {
  tables = {
    { c = "pow/pow.c", rust = "src/pow/fast.rs", name = "CY", array = "cy", kind = "f64", vis = "" },
    { c = "pow/pow.c", rust = "src/pow/exact.rs", name = "XMAX", array = "xmax", kind = "u64_text", vis = "" },
    { c = "pow/pow.c", rust = "src/pow/mod.rs", name = "CS", array = "cs", kind = "f64", vis = "" },
    { c = "pow/pow.c", rust = "src/pow/mod.rs", name = "ERR", array = "err", kind = "f64", vis = "" },
    { c = "pow/pow.c", rust = "src/pow/fast.rs", name = "CM", array = "cm", kind = "int:u32", vis = "" },
  },
}
