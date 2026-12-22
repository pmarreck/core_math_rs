-- The tables of cr_expf (binary32).
return {
  c = "binary32/exp/expf.c",
  tables = {
    { rust = "src/expf/tables.rs", name = "C", array = "c", kind = "f64", doc = "The coefficients of the accurate path's polynomial (`c` of `cr_expf`)." },
    { rust = "src/expf/tables.rs", name = "B", array = "b", kind = "f64", doc = "The coefficients of the fast path's polynomial (`b` of `cr_expf`)." },
    { rust = "src/expf/tables.rs", name = "TB", array = "tb", kind = "u64", doc = "The bits of 2^(i/64) for 0 <= i < 64 (`tb` of `cr_expf`)." },
  },
}
