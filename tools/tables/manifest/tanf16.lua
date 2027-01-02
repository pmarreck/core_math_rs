-- Four binary32 tables used by the binary16 tangent addition formula.
return {
  c = "binary16/tan/tanf16.c",
  tables = {
    { rust = "src/tanf16/tables.rs", name = "S1", array = "S1", kind = "b32", doc = "Sine of the high part of the input, indexed by the top 11 bits." },
    { rust = "src/tanf16/tables_c1.rs", name = "C1", array = "C1", kind = "b32", doc = "Cosine of the high part of the input." },
    { rust = "src/tanf16/tables_s2.rs", name = "S2", array = "S2", kind = "b32", doc = "Sine of the remainder, indexed by sign, exponent and the five low fraction bits." },
    { rust = "src/tanf16/tables_c2.rs", name = "C2", array = "C2", kind = "b32", doc = "Cosine of the remainder." },
  },
}
