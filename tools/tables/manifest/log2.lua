-- The tables of cr_log2.
return {
  c = "log2/log2.c",
  tables = {
    { rust = "src/log2/tables.rs", name = "B", array = "B", kind = "pair_u16_i16" },
    { rust = "src/log2/tables.rs", name = "R1", array = "r1", kind = "f64" },
    { rust = "src/log2/tables.rs", name = "R2", array = "r2", kind = "f64" },
    { rust = "src/log2/tables.rs", name = "L1", array = "l1", kind = "f64" },
    { rust = "src/log2/tables.rs", name = "L2", array = "l2", kind = "f64" },
    { rust = "src/log2/refine_tables.rs", name = "T1", array = "t1", kind = "f64" },
    { rust = "src/log2/refine_tables.rs", name = "T2", array = "t2", kind = "f64" },
    { rust = "src/log2/refine_tables.rs", name = "T3", array = "t3", kind = "f64" },
    { rust = "src/log2/refine_tables.rs", name = "T4", array = "t4", kind = "f64" },
    { rust = "src/log2/refine_tables.rs", name = "LL", array = "LL", kind = "f64" },
    { rust = "src/log2/refine_tables.rs", name = "CY", array = "cy", kind = "f64" },
    { rust = "src/log2/refine_tables.rs", name = "CL", array = "cl", kind = "f64" },
  },
}
