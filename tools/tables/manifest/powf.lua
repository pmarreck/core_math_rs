-- The tables of cr_powf (binary32).
return {
  c = "binary32/pow/powf.c",
  tables = {
    { rust = "src/powf/tables.rs", name = "IX", array = "ix", kind = "f64", doc = "The approximate reciprocals of the significands (`ix` of `cr_powf`)." },
    { rust = "src/powf/tables.rs", name = "LIX", array = "lix", kind = "f64", doc = "The logarithms of those reciprocals, a high and a low part (`lix` of `cr_powf`)." },
    { rust = "src/powf/tables.rs", name = "C", array = "c", kind = "f64", doc = "The coefficients of the polynomial for the logarithm (`c` of `cr_powf`)." },
    { rust = "src/powf/tables.rs", name = "CE", array = "ce", nth = 1, kind = "f64", doc = "The coefficients of the polynomial for the exponential (the first `ce` of `cr_powf`)." },
    { rust = "src/powf/tables.rs", name = "TB", array = "tb", kind = "f64", doc = "The values 2^(i/16) for 0 <= i < 16 (`tb` of `cr_powf`)." },
    { rust = "src/powf/accurate_tables.rs", name = "CH", array = "ch", kind = "f64", doc = "The coefficients of the double-double polynomial for the logarithm (`ch` of `as_powf_accurate2`)." },
    { rust = "src/powf/accurate_tables.rs", name = "CE2", array = "ce", nth = 2, kind = "f64", doc = "The coefficients of the double-double polynomial for the exponential (`ce` of `as_powf_accurate2`)." },
    { rust = "src/powf/accurate_tables.rs", name = "XMAX", array = "xmax", kind = "int:u32", doc = "For 1 <= y <= 15, the largest odd m such that m^y fits in 24 bits (`xmax` of `is_exact`)." },
  },
}
