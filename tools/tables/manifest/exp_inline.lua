-- The coefficient tables written inside the functions of cr_exp.
return {
  tables = {
    { c = "exp/exp.c", rust = "src/exp/mod.rs", name = "CH", array = "ch", nth = 2, kind = "f64", vis = "" },
    { c = "exp/exp.c", rust = "src/exp/accurate.rs", name = "CH", array = "ch", kind = "f64", vis = "" },
  },
}
