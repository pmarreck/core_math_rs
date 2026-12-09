-- The tables of cr_tan.
return {
  c = "tan/tan.c",
  tables = {
    { rust = "src/tan/dint_tables.rs", name = "TINV", array = "Tinv", kind = "u64" },
    { rust = "src/tan/tables.rs", name = "T", array = "T", kind = "u64" },
    { rust = "src/tan/tables.rs", name = "PSFAST", array = "PSfast", kind = "f64" },
    { rust = "src/tan/tables.rs", name = "PCFAST", array = "PCfast", kind = "f64" },
    { rust = "src/tan/tables.rs", name = "PS", array = "PS", kind = "dint" },
    { rust = "src/tan/tables.rs", name = "PC", array = "PC", kind = "dint" },
    { rust = "src/tan/tables_s.rs", name = "S", array = "S", kind = "dint" },
    { rust = "src/tan/tables_c.rs", name = "C", array = "C", kind = "dint" },
    { rust = "src/tan/tables_sc.rs", name = "SC", array = "SC", kind = "f64", split = 64 },
  },
}
