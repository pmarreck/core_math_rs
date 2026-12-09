-- The tables of cr_asin.
return {
  c = "asin/asin.c",
  tables = {
    { rust = "src/asin/tables.rs", name = "CC", array = "cc", kind = "f64" },
    { rust = "src/asin/refine_tables.rs", name = "S", array = "s", kind = "f64" },
    { rust = "src/asin/refine_tables.rs", name = "DB", array = "db", kind = "f64" },
  },
}
