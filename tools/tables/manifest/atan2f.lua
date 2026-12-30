-- The tables of cr_atan2f (binary32).
return {
  c = "binary32/atan2/atan2f.c",
  tables = {
    { rust = "src/atan2f/tables.rs", name = "CN", array = "cn", kind = "f64", doc = "The coefficients of the numerator of the rational approximation (`cn` of `cr_atan2f`)." },
    { rust = "src/atan2f/tables.rs", name = "CD", array = "cd", kind = "f64", doc = "The coefficients of its denominator (`cd` of `cr_atan2f`)." },
    { rust = "src/atan2f/tables.rs", name = "C", array = "c", kind = "f64", doc = "The coefficients of the double-double polynomial of the accurate path, each a high and a low part (`c` of `cr_atan2f`)." },
  },
}
