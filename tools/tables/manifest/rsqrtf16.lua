-- CORE-MATH's binary16 reciprocal square root tables.
return {
  c = "binary16/rsqrt/rsqrtf16.c",
  tables = {
    { rust = "src/rsqrtf16/tables.rs", name = "T1", array = "T1", kind = "b32", doc = "Binary32 reciprocal square roots indexed by the binary16 exponent." },
    { rust = "src/rsqrtf16/tables.rs", name = "T2", array = "T2", kind = "b32", doc = "Binary32 reciprocal square roots indexed by the ten fraction bits." },
    { rust = "src/rsqrtf16/tables.rs", name = "T3", array = "T3", kind = "b32", doc = "Binary32 reciprocal square roots for subnormal arguments." },
  },
}
