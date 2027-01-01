-- The tables of cr_expf16 (binary16).
return {
  c = "binary16/exp/expf16.c",
  tables = {
    { rust = "src/expf16/tables.rs", name = "T1", array = "T1", kind = "b32", doc = "The bits of the floats `T1` of `cr_expf16`: exp(x1) to nearest for the x1 whose binary16 encoding is `i1 * 2^5` (2048 of them, the inexact NaN and infinity encodings included)." },
    { rust = "src/expf16/tables_t2.rs", name = "T2", array = "T2", kind = "b32", doc = "The bits of the floats `T2` of `cr_expf16`: exp(x2) to nearest for the remainders x2 (2048 of them)." },
  },
}
