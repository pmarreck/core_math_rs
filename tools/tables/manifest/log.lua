-- The tables of cr_log; the double-double tables of the accurate path are in log/dint.h.
return {
  tables = {
    { c = "log/log.c", rust = "src/log/tables.rs", name = "INVERSE", array = "_INVERSE", kind = "f64" },
    { c = "log/log.c", rust = "src/log/tables.rs", name = "P", array = "P", kind = "f64" },
    { c = "log/log.c", rust = "src/log/log_tables.rs", name = "LOG_INV", array = "_LOG_INV", kind = "f64" },
    { c = "log/dint.h", rust = "src/log/dint_tables.rs", name = "INVERSE_2", array = "_INVERSE_2", kind = "dint" },
    { c = "log/dint.h", rust = "src/log/dint_tables.rs", name = "P_2", array = "P_2", kind = "dint" },
    { c = "log/dint.h", rust = "src/log/dint_log_tables.rs", name = "LOG_INV_2", array = "_LOG_INV_2", kind = "dint" },
  },
}
