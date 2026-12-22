-- The tables of cr_logf (binary32).
return {
  c = "binary32/log/logf.c",
  tables = {
    { rust = "src/logf/tables.rs", name = "TR", array = "tr", kind = "f64", doc = "The reciprocals that reduce the argument (`tr` of `cr_logf`)." },
    { rust = "src/logf/tables.rs", name = "TL", array = "tl", kind = "f64", doc = "The logarithms of those reciprocals (`tl` of `cr_logf`)." },
    { rust = "src/logf/tables.rs", name = "B", array = "b", kind = "f64", doc = "The coefficients of the fast path's polynomial (`b` of `cr_logf`)." },
    { rust = "src/logf/tables.rs", name = "C", array = "c", kind = "f64", doc = "The coefficients of the accurate path's polynomial (`c` of `cr_logf`)." },
  },
}
