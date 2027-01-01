-- The tables of cr_logf16 (binary16).
return {
  c = "binary16/log/logf16.c",
  tables = {
    { rust = "src/logf16/tables.rs", name = "T1", array = "T1", kind = "b32", doc = "The bits of the floats `T1` of `cr_logf16`: log(x1) for the x1 whose binary16 encoding is `i1 * 2^10`, 32 of them (the exponent)." },
    { rust = "src/logf16/tables.rs", name = "T2", array = "T2", kind = "b32", doc = "The bits of the floats `T2` of `cr_logf16`: log(x2) for 1 <= x2 < 2, the 10 low bits of whose encoding index the table." },
    { rust = "src/logf16/tables.rs", name = "T3", array = "T3", kind = "b32", doc = "The bits of the floats `T3` of `cr_logf16`: log(x) for a subnormal x, whose encoding indexes the table (entry 0 is -infinity)." },
  },
}
