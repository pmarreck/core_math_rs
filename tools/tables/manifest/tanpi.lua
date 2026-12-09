-- The tables of cr_tanpi.
return {
  c = "tanpi/tanpi.c",
  tables = {
    { rust = "src/tanpi/tables.rs", name = "DB", array = "db", nth = 1, kind = "f64" },
    { rust = "src/tanpi/tables.rs", name = "T", array = "T", nth = 1, kind = "f64" },
    { rust = "src/tanpi/mod.rs", name = "C", array = "c", nth = 1, kind = "f64", vis = "" },
    { rust = "src/tanpi/mod.rs", name = "S2", array = "s2", nth = 1, kind = "f64", vis = "" },
    { rust = "src/tanpi/accurate.rs", name = "CH", array = "ch", nth = 1, kind = "f64", vis = "" },
    { rust = "src/tanpi/accurate.rs", name = "CL", array = "cl", nth = 1, kind = "f64", vis = "" },
    { rust = "src/tanpi/small.rs", name = "C2", array = "c2", nth = 1, kind = "f64", vis = "" },
    { rust = "src/tanpi/small.rs", name = "CH2", array = "ch", nth = 2, kind = "f64", vis = "" },
    { rust = "src/tanpi/small.rs", name = "CL2", array = "cl", nth = 2, kind = "f64", vis = "" },
  },
}
