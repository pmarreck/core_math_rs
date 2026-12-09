-- The tables written inside the functions of cr_exp2.
return {
  tables = {
    { c = "exp2/exp2.c", rust = "src/exp2/mod.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "exp2/exp2.c", rust = "src/exp2/accurate.rs", name = "CD", array = "cd", kind = "f64", vis = "" },
    { c = "exp2/exp2.c", rust = "src/exp2/accurate.rs", name = "DB", array = "db", kind = "u64_of_f64" },
    { c = "exp2/exp2.c", rust = "src/exp2/accurate.rs", name = "S2", array = "s2", kind = "u64" },
  },
}
