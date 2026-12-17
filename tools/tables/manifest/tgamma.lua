-- The tables of cr_tgamma: the small-argument and central polynomials of the fast path, the polynomials
-- of the accurate path (one pair ch/cl per interval of 2 x, in the order of the C: x > 160 down to x < 8),
-- the table of exceptional inputs and the tables of the helpers (as_logd, as_sinpid, as_expd and
-- as_lgamma_asym).
local tables = {
  { rust = "src/tgamma/tables.rs", name = "DB", array = "db", kind = "f64", doc = "The inputs whose rounding the accurate path cannot decide: `db[][3]`, the argument and the two parts of its result." },
  { rust = "src/tgamma/tables.rs", name = "CC_FAST", array = "cc", nth = 2, kind = "f64", doc = "The double-double coefficients of the fast path for |x| < 1/4." },
  { rust = "src/tgamma/tables.rs", name = "C_FAST", array = "c", nth = 2, kind = "f64", doc = "The double coefficients of the fast path for |x| < 1/4." },
  { rust = "src/tgamma/tables.rs", name = "CC_MID", array = "cc", nth = 3, kind = "f64", doc = "The double-double coefficients of the central fast path." },
  { rust = "src/tgamma/tables.rs", name = "C_MID", array = "c", nth = 3, kind = "f64", doc = "The double coefficients of the central fast path." },
  { rust = "src/tgamma/tables.rs", name = "SGN", array = "sgn", kind = "f64", doc = "The signs of the underflow of the largest negative arguments." },
  { rust = "src/tgamma/accurate_tables.rs", name = "CC_SMALL", array = "cc", nth = 1, kind = "f64", doc = "The double-double coefficients of the accurate path for |x| < 1/4." },
  { rust = "src/tgamma/accurate_tables.rs", name = "C_SMALL", array = "c", nth = 1, kind = "f64", doc = "The double coefficients of the accurate path for |x| < 1/4." },
  { rust = "src/tgamma/asym_tables.rs", name = "B", array = "B", kind = "pair_u16_i16", doc = "The corrections of the index of as_logd." },
  { rust = "src/tgamma/asym_tables.rs", name = "R1", array = "r1", kind = "f64", doc = "The first factors of the reduction of as_logd." },
  { rust = "src/tgamma/asym_tables.rs", name = "R2", array = "r2", kind = "f64", doc = "The second factors of the reduction of as_logd." },
  { rust = "src/tgamma/asym_tables.rs", name = "L1", array = "l1", kind = "f64", doc = "The logarithms of the first factors." },
  { rust = "src/tgamma/asym_tables.rs", name = "L2", array = "l2", kind = "f64", doc = "The logarithms of the second factors." },
  { rust = "src/tgamma/asym_tables.rs", name = "LOG_C", array = "c", nth = 4, kind = "f64", doc = "The coefficients of as_logd." },
  { rust = "src/tgamma/asym_tables.rs", name = "ST", array = "st", kind = "f64", doc = "The sines and cosines of as_sinpid." },
  { rust = "src/tgamma/asym_tables.rs", name = "SINPI_C", array = "c", nth = 5, kind = "f64", doc = "The cosine coefficients of as_sinpid." },
  { rust = "src/tgamma/asym_tables.rs", name = "SINPI_S", array = "s", nth = 1, kind = "f64", doc = "The sine coefficients of as_sinpid." },
  { rust = "src/tgamma/asym_tables.rs", name = "E0", array = "E0", kind = "f64", doc = "The first table of as_expd." },
  { rust = "src/tgamma/asym_tables.rs", name = "E1", array = "E1", kind = "f64", doc = "The second table of as_expd." },
  { rust = "src/tgamma/asym_tables.rs", name = "EXP_C", array = "c", nth = 6, kind = "f64", doc = "The coefficients of as_expd." },
  { rust = "src/tgamma/asym_tables.rs", name = "ASYM_C_LARGE", array = "c", nth = 7, kind = "f64", doc = "The coefficients of as_lgamma_asym for arguments above 11.5." },
  { rust = "src/tgamma/asym_tables.rs", name = "ASYM_C_SMALL", array = "c", nth = 8, kind = "f64", doc = "The coefficients of as_lgamma_asym for the other arguments." },
}
-- The polynomials of the accurate path, one pair per branch of the C.
local branches = { "160", "128", "96", "64", "32", "26", "16", "8", "0" }
local files = { "a", "a", "a", "b", "b", "b", "c", "c", "c" }
for n, branch in ipairs(branches) do
  local rust = "src/tgamma/accurate_tables_" .. files[n] .. ".rs"
  tables[#tables + 1] = { rust = rust, name = "CH_" .. branch, array = "ch", nth = n, kind = "f64", doc = "The coefficients of the leading terms of the accurate path (branch " .. branch .. ")." }
  tables[#tables + 1] = { rust = rust, name = "CL_" .. branch, array = "cl", nth = n, kind = "f64", doc = "The double-double coefficients of the trailing terms of the accurate path (branch " .. branch .. ")." }
end
return { c = "tgamma/tgamma.c", tables = tables }
