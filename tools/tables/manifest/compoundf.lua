-- The tables of cr_compoundf (binary32).
return {
  c = "binary32/compound/compoundf.c",
  tables = {
    { rust = "src/compoundf/tables.rs", name = "INV", array = "inv", kind = "f64", doc = "The approximate reciprocals of the significand's intervals (`inv` of `cr_compoundf`)." },
    { rust = "src/compoundf/tables.rs", name = "LOG2INV", array = "log2inv", kind = "f64", doc = "The double-double approximations of -log2 of those reciprocals (`log2inv` of `cr_compoundf`)." },
    { rust = "src/compoundf/tables.rs", name = "EXP2_T", array = "exp2_T", kind = "f64", doc = "The multiples (i-16)/2^5 of the reduction of the exponential (`exp2_T` of `cr_compoundf`)." },
    { rust = "src/compoundf/tables.rs", name = "EXP2_U", array = "exp2_U", kind = "f64", doc = "The double-double approximations of 2^exp2_T[i] (`exp2_U` of `cr_compoundf`)." },
    { rust = "src/compoundf/tables.rs", name = "P1", array = "P", kind = "f64", doc = "The polynomial of the fast logarithm, the coefficient of degree i at index i (`P` of `p1`)." },
    { rust = "src/compoundf/tables.rs", name = "Q1", array = "Q", kind = "f64", doc = "The polynomial of the fast exponential (`Q` of `q1`)." },
    { rust = "src/compoundf/accurate_tables.rs", name = "SCALE", array = "scale", kind = "f64", doc = "The powers 2^(29-i) that divide a number by 2^e (`scale` of `log2p1_accurate`)." },
    { rust = "src/compoundf/accurate_tables.rs", name = "P2", array = "P2", kind = "f64", doc = "The polynomial of the accurate logarithm (`P2` of `p2`)." },
    { rust = "src/compoundf/accurate_tables.rs", name = "Q2", array = "Q2", kind = "f64", doc = "The polynomial of the accurate exponential (`Q2` of `q2`)." },
    { rust = "src/compoundf/accurate_tables.rs", name = "ERR", array = "Err", kind = "f64", doc = "The error bounds of the rounding test of the accurate path (`Err` of `exp2_2`)." },
    { rust = "src/compoundf/accurate_tables.rs", name = "XMAX", array = "xmax", kind = "u64", doc = "For 1 <= y <= 15, the largest odd m such that m^y fits in 25 bits (`xmax` of `is_exact_or_midpoint`)." },
  },
}
