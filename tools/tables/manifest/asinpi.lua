-- The tables of cr_asinpi, including the arrays written inside its functions.
return {
  c = "asinpi/asinpi.c",
  tables = {
    { rust = "src/asinpi/tables.rs", name = "S", array = "s", nth = 2, kind = "u64" },
    { rust = "src/asinpi/tables.rs", name = "SH", array = "sh", nth = 1, kind = "u64" },
    { rust = "src/asinpi/tables.rs", name = "A", array = "a", nth = 1, kind = "u64" },
    { rust = "src/asinpi/tables.rs", name = "B", array = "b", nth = 2, kind = "u64" },
    { rust = "src/asinpi/acc_tables.rs", name = "ACC_S", array = "s", nth = 1, kind = "u128_words" },
    { rust = "src/asinpi/acc_tables.rs", name = "PASIN_B", array = "b", nth = 1, kind = "u64" },
    { rust = "src/asinpi/acc_tables.rs", name = "PASIN_CH", array = "ch", nth = 1, kind = "u128_words" },
    { rust = "src/asinpi/acc_tables.rs", name = "ACC_CH", array = "ch", nth = 2, kind = "f64" },
    { rust = "src/asinpi/mod.rs", name = "CH", array = "ch", nth = 3, kind = "f64", vis = "" },
    { rust = "src/asinpi/small.rs", name = "EXCEPTIONS", array = "exceptions", nth = 1, kind = "f64", vis = "" },
  },
}
