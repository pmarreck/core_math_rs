-- The tables of cr_atan2pi (and the one inside the tint.h of atan2pi, in tint.rs).
return {
  c = "atan2pi/atan2pi.c",
  tables = {
    { rust = "src/atan2pi/refine_tables.rs", name = "P", array = "P", kind = "tint" },
    { rust = "src/atan2pi/refine_tables.rs", name = "Q", array = "Q", kind = "tint" },
    { rust = "src/atan2pi/tables_pfast.rs", name = "PFAST", array = "Pfast", kind = "f64", split = 30 },
    { rust = "src/atan2pi/tables.rs", name = "XFAST", array = "Xfast", kind = "f64" },
    { rust = "src/atan2pi/tables.rs", name = "ERR_FAST", array = "err_fast", kind = "f64" },
    { rust = "src/atan2pi/tint.rs", name = "S", array = "S", kind = "f64", vis = "", c = "atan2pi/tint.h" },
    { rust = "src/atan2pi/tint.rs", name = "SCALE", array = "scale", kind = "f64", vis = "", c = "atan2pi/tint.h" },
    { rust = "src/atan2pi/tint.rs", name = "LSCALE", array = "lscale", kind = "int:i64", vis = "", c = "atan2pi/tint.h" },
  },
}
