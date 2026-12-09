-- The tables of cr_pow: the doubles (pow.h), the double-doubles (dint.h) and
-- the quadruple-word numbers (qint.h) of its three iterations.
return {
  tables = {
    { c = "pow/pow.h", rust = "src/pow/tables.rs", name = "INVERSE", array = "_INVERSE", kind = "f64" },
    { c = "pow/pow.h", rust = "src/pow/log_tables.rs", name = "LOG_INV", array = "_LOG_INV", kind = "f64" },
    { c = "pow/pow.h", rust = "src/pow/tables.rs", name = "T1", array = "T1", kind = "f64" },
    { c = "pow/pow.h", rust = "src/pow/tables.rs", name = "T2", array = "T2", kind = "f64" },
    { c = "pow/pow.h", rust = "src/pow/tables.rs", name = "P_1", array = "P_1", kind = "f64" },
    { c = "pow/pow.h", rust = "src/pow/tables.rs", name = "Q_1", array = "Q_1", kind = "f64" },
    { c = "pow/dint.h", rust = "src/pow/dint_inverse_tables.rs", name = "INVERSE_2_1", array = "_INVERSE_2_1", kind = "dint" },
    { c = "pow/dint.h", rust = "src/pow/dint_inverse_tables.rs", name = "INVERSE_2_2", array = "_INVERSE_2_2", kind = "dint" },
    { c = "pow/dint.h", rust = "src/pow/dint_log_tables.rs", name = "LOG_INV_2_1", array = "_LOG_INV_2_1", kind = "dint" },
    { c = "pow/dint.h", rust = "src/pow/dint_log_tables.rs", name = "LOG_INV_2_2", array = "_LOG_INV_2_2", kind = "dint" },
    { c = "pow/dint.h", rust = "src/pow/dint_tables.rs", name = "T1_2", array = "T1_2", kind = "dint" },
    { c = "pow/dint.h", rust = "src/pow/dint_tables.rs", name = "T2_2", array = "T2_2", kind = "dint" },
    { c = "pow/dint.h", rust = "src/pow/dint_tables.rs", name = "P_2", array = "P_2", kind = "dint" },
    { c = "pow/dint.h", rust = "src/pow/dint_tables.rs", name = "Q_2", array = "Q_2", kind = "dint" },
    { c = "pow/qint.h", rust = "src/pow/qint_inverse_1.rs", name = "INVERSE_3_1", array = "_INVERSE_3_1", kind = "qint" },
    { c = "pow/qint.h", rust = "src/pow/qint_inverse_2.rs", name = "INVERSE_3_2", array = "_INVERSE_3_2", kind = "qint" },
    { c = "pow/qint.h", rust = "src/pow/qint_log_inv_1.rs", name = "LOG_INV_3_1", array = "_LOG_INV_3_1", kind = "qint", split = 55 },
    { c = "pow/qint.h", rust = "src/pow/qint_log_inv_2.rs", name = "LOG_INV_3_2", array = "_LOG_INV_3_2", kind = "qint", split = 55 },
    { c = "pow/qint.h", rust = "src/pow/qint_t1.rs", name = "T1_3", array = "T1_3", kind = "qint", split = 55 },
    { c = "pow/qint.h", rust = "src/pow/qint_t2.rs", name = "T2_3", array = "T2_3", kind = "qint", split = 55 },
    { c = "pow/qint.h", rust = "src/pow/qint_tables.rs", name = "P_3", array = "P_3", kind = "qint" },
    { c = "pow/qint.h", rust = "src/pow/qint_tables.rs", name = "Q_3", array = "Q_3", kind = "qint" },
  },
}
