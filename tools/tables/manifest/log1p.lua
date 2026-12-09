-- The tables of cr_log1p: the quadripartite scheme of the accurate path (rt and ln) and the tables of the
-- fast path (rf and lf).
return {
  c = "log1p/log1p.c",
  tables = {
    { rust = "src/log1p/tables.rs", name = "RT", array = "rt", kind = "f64", doc = "The factors `rt[4][16]` of the quadripartite scheme centered around zero." },
    { rust = "src/log1p/tables.rs", name = "RF", array = "rf", kind = "f64", doc = "The reciprocals `rf[64]` of the fast path, approximately from 1/sqrt(2) to sqrt(2)." },
    { rust = "src/log1p/tables.rs", name = "LF", array = "lf", kind = "f64", doc = "The logarithms `lf[64][2]` of the fast path: -ln(rf[][]) = lf[][1] + lf[][0]." },
    { rust = "src/log1p/refine_tables.rs", name = "LN", array = "ln", kind = "f64", doc = "The logarithms `ln[4][16][3]` of the accurate path: -ln(rt[][]) = ln[][][2] + ln[][][1] + ln[][][0]." },
  },
}
