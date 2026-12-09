-- The tables of cr_log10; the double-double tables of the accurate path are in log10/dint.h.
return {
  tables = {
    { c = "log10/log10.c", rust = "src/log10/tables.rs", name = "INVERSE", array = "_INVERSE", kind = "f64" },
    { c = "log10/log10.c", rust = "src/log10/tables.rs", name = "P", array = "P", kind = "f64" },
    { c = "log10/log10.c", rust = "src/log10/log_tables.rs", name = "LOG_INV", array = "_LOG_INV", kind = "f64" },
    { c = "log10/dint.h", rust = "src/log10/dint_tables.rs", name = "INVERSE_2", array = "_INVERSE_2", kind = "dint" },
    { c = "log10/dint.h", rust = "src/log10/dint_tables.rs", name = "P_2", array = "P_2", kind = "dint" },
    { c = "log10/dint.h", rust = "src/log10/dint_log_tables.rs", name = "LOG_INV_2", array = "_LOG_INV_2", kind = "dint" },
  },
}
