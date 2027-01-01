-- The tables of cr_sinf16 (binary16).
return {
  c = "binary16/sin/sinf16.c",
  tables = {
    { rust = "src/sinf16/tables.rs", name = "S1", array = "S1", kind = "b32", doc = "The bits of the floats `S1` of `cr_sinf16`: sin(x1) to nearest for the x1 whose binary16 encoding is `i1 * 2^5` (2048 of them)." },
    { rust = "src/sinf16/tables_c1.rs", name = "C1", array = "C1", kind = "b32", doc = "The bits of the floats `C1` of `cr_sinf16`: cos(x1) to nearest for the same x1." },
    { rust = "src/sinf16/tables_s2.rs", name = "S2", array = "S2", kind = "b32", doc = "The bits of the floats `S2` of `cr_sinf16`: sin(x2) to nearest for the remainders x2 (2048 of them)." },
    { rust = "src/sinf16/tables_c2.rs", name = "C2", array = "C2", kind = "b32", doc = "The bits of the floats `C2` of `cr_sinf16`: cos(x2) to nearest for the same remainders." },
  },
}
