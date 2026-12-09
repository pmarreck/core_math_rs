-- The tables of cr_acos.
return {
  c = "acos/acos.c",
  tables = {
    { rust = "src/acos/tables.rs", name = "CC", array = "cc", kind = "f64" },
    { rust = "src/acos/tables.rs", name = "S", array = "s", kind = "f64" },
  },
}
