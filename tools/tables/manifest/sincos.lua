-- The tables of cr_sincos.
return {
  c = "sincos/sincos.c",
  tables = {
    { rust = "src/sincos/tables.rs", name = "T", array = "_T", kind = "u64" },
    { rust = "src/sincos/tables_u1.rs", name = "U1", array = "U1", kind = "f64", split = 64 },
    { rust = "src/sincos/tables_u2.rs", name = "U2", array = "U2", kind = "f64", split = 64 },
    { rust = "src/sincos/accurate_tables.rs", name = "PS", array = "PS", kind = "u128" },
    { rust = "src/sincos/accurate_tables.rs", name = "PC", array = "PC", kind = "u128" },
    { rust = "src/sincos/accurate_tables.rs", name = "S1U", array = "S1u", kind = "u128" },
    { rust = "src/sincos/accurate_tables.rs", name = "S2U", array = "S2u", kind = "u128" },
    { rust = "src/sincos/accurate_tables.rs", name = "C2U", array = "C2u", kind = "u128" },
    { rust = "src/sincos/mod.rs", name = "SGN", array = "Sgn", nth = 2, kind = "f64", vis = "" },
  },
}
