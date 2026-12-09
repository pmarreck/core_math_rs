-- The tables of cr_sinpi.
return {
  c = "sinpi/sinpi.c",
  tables = {
    { rust = "src/sinpi/tables.rs", name = "SN", array = "Sn", nth = 1, kind = "f64" },
    { rust = "src/sinpi/tables.rs", name = "SM", array = "Sm", nth = 1, kind = "f64" },
    { rust = "src/sinpi/tables.rs", name = "CM", array = "Cm", nth = 1, kind = "f64" },
    { rust = "src/sinpi/tables.rs", name = "SN2", array = "Sn", nth = 2, kind = "f64" },
    { rust = "src/sinpi/tables.rs", name = "SM2", array = "Sm", nth = 2, kind = "f64" },
    { rust = "src/sinpi/tables.rs", name = "CM2", array = "Cm", nth = 2, kind = "f64" },
    { rust = "src/sinpi/sincosn.rs", name = "SGN", array = "sgn", nth = 1, kind = "f64", vis = "" },
    { rust = "src/sinpi/refine.rs", name = "ZERO_CH", array = "ch", nth = 1, kind = "f64", vis = "" },
    { rust = "src/sinpi/refine.rs", name = "ZERO_CL", array = "cl", nth = 1, kind = "f64", vis = "" },
    { rust = "src/sinpi/refine.rs", name = "SH", array = "sh", nth = 1, kind = "f64", vis = "" },
    { rust = "src/sinpi/refine.rs", name = "CH", array = "ch", nth = 2, kind = "f64", vis = "" },
    { rust = "src/sinpi/refine.rs", name = "DB", array = "db", nth = 1, kind = "i32_f64x3", vis = "" },
    { rust = "src/sinpi/mod.rs", name = "SN_C", array = "sn", nth = 1, kind = "f64", vis = "" },
    { rust = "src/sinpi/mod.rs", name = "CN_C", array = "cn", nth = 1, kind = "f64", vis = "" },
    { rust = "src/sinpi/mod.rs", name = "SMALL_C", array = "c", nth = 1, kind = "f64", vis = "" },
  },
}
