-- The tables of cr_atan.
return {
  c = "atan/atan.c",
  tables = {
    { rust = "src/atan/tables.rs", name = "A", array = "A", kind = "f64" },
    { rust = "src/atan/tables.rs", name = "C", array = "c", kind = "u16" },
    { rust = "src/atan/refine.rs", name = "DB", array = "db", kind = "f64", vis = "" },
  },
}
