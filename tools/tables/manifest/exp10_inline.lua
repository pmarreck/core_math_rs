-- The tables written inside the functions of cr_exp10, and its database of exceptional cases.
return {
  tables = {
    { c = "exp10/exp10.c", rust = "src/exp10/mod.rs", name = "CH", array = "ch", kind = "f64", vis = "" },
    { c = "exp10/exp10.c", rust = "src/exp10/accurate.rs", name = "C", array = "c", kind = "f64", vis = "" },
    { c = "exp10/exp10.c", rust = "src/exp10/accurate.rs", name = "DB", array = "db", kind = "u64_of_f64" },
    { c = "exp10/exp10.c", rust = "src/exp10/accurate.rs", name = "S2", array = "s2", kind = "u64" },
  },
}
