-- The coefficient tables written inside the functions of cr_log1p (the four `c` of cr_log1p, in the order
-- of the C: tiny, small, medium and large arguments) and of as_log1p_refine.
return {
  tables = {
    { c = "log1p/log1p.c", rust = "src/log1p/mod.rs", name = "C_TINY", array = "c", nth = 1, kind = "f64", vis = "" },
    { c = "log1p/log1p.c", rust = "src/log1p/mod.rs", name = "C_SMALL", array = "c", nth = 2, kind = "f64", vis = "" },
    { c = "log1p/log1p.c", rust = "src/log1p/mod.rs", name = "C_MEDIUM", array = "c", nth = 3, kind = "f64", vis = "" },
    { c = "log1p/log1p.c", rust = "src/log1p/mod.rs", name = "C_LARGE", array = "c", nth = 4, kind = "f64", vis = "" },
    { c = "log1p/log1p.c", rust = "src/log1p/mod.rs", name = "SC", array = "sc", kind = "f64", vis = "" },
    { c = "log1p/log1p.c", rust = "src/log1p/refine.rs", name = "CZ", array = "cz", kind = "f64", vis = "" },
    { c = "log1p/log1p.c", rust = "src/log1p/refine.rs", name = "CZL", array = "czl", kind = "f64", vis = "" },
    { c = "log1p/log1p.c", rust = "src/log1p/refine.rs", name = "CY", array = "cy", kind = "f64", vis = "" },
    { c = "log1p/log1p.c", rust = "src/log1p/refine.rs", name = "CL", array = "cl", kind = "f64", vis = "" },
  },
}
