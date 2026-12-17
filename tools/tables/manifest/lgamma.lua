-- The tables of cr_lgamma: the piecewise polynomials of the fast path, the tables of its logarithm, the
-- exceptions, and the tables of the accurate path (the polynomials near the roots of lgamma, the
-- logarithm and sin(pi x) in triple-double, and the asymptotic expansion).
local function t(rust, name, array, kind, doc, nth)
  return { rust = "src/lgamma/" .. rust, name = name, array = array, kind = kind, doc = doc, nth = nth }
end
local tables = {
  t("tables.rs", "UBRD", "ubrd", "int:u32", "The upper bounds of the intervals of the piecewise approximation (bits of |x| shifted)."),
  t("tables.rs", "OFFS", "offs", "f64", "The offsets of the intervals of the piecewise approximation."),
  t("tables.rs", "CL", "cl", "f64", "The low-order coefficients `cl[19][8]` of the piecewise approximation.", 1),
  t("ch_tables.rs", "CH", "ch", "f64", "The high-order coefficients `ch[19][13][2]` of the piecewise approximation."),
  t("tables.rs", "C0_SMALL", "c0", "f64", "The coefficients of the fast path for |x| < 1/32.", 2),
  t("tables.rs", "Q_SMALL", "q", "f64", "The low coefficients of the fast path for |x| < 1/32.", 1),
  t("tables.rs", "ASYM_C", "c", "f64", "The leading coefficients of the asymptotic expansion of the fast path.", 18),
  t("tables.rs", "ASYM_Q", "q", "f64", "The trailing coefficients of the asymptotic expansion of the fast path.", 2),
  t("log_tables.rs", "B", "B", "pair_u16_i16", "The corrections of the index of as_logd.", 1),
  t("log_tables.rs", "R1", "r1", "f64", "The first factors of the reduction of as_logd.", 1),
  t("log_tables.rs", "R2", "r2", "f64", "The second factors of the reduction of as_logd.", 1),
  t("log_tables.rs", "L1", "l1", "f64", "The logarithms of the first factors."),
  t("log_tables.rs", "L2", "l2", "f64", "The logarithms of the second factors."),
  t("log_tables.rs", "LOG_C", "c", "f64", "The coefficients of as_logd.", 19),
  t("accurate_tables.rs", "DB", "db", "f64", "The inputs whose rounding the accurate path cannot decide: `db[][3]`."),
  t("accurate_tables.rs", "C0", "c0", "f64", "The coefficients of (lgamma(x) + ln|x|)/x for |x| <= 1/4.", 1),
  t("accurate_tables.rs", "BB", "b", "f64", "The coefficients of lgamma(1.5 + x) for |x| <= 1/4."),
  t("log_acc_tables.rs", "B_ACC", "B", "pair_u16_i16", "The corrections of the index of as_logd_accurate.", 2),
  t("log_acc_tables.rs", "R1_ACC", "r1", "f64", "The first factors of as_logd_accurate.", 2),
  t("log_acc_tables.rs", "R2_ACC", "r2", "f64", "The second factors of as_logd_accurate.", 2),
  t("log_acc_tables.rs", "H1", "h1", "f64", "The triple-double logarithms of the first factors."),
  t("log_acc_tables.rs", "H2", "h2", "f64", "The triple-double logarithms of the second factors."),
  t("log_acc_tables.rs", "LOGA_C", "c", "f64", "The coefficients of as_logd_accurate.", 20),
  t("sinpi_tables.rs", "STPI", "stpi", "f64", "The sines and cosines of the table of as_sinpipid."),
  t("sinpi_tables.rs", "SP_TINY_C", "c", "f64", "The constants of as_sinpipid near the zero of sin(pi x) at 1.", 21),
  t("sinpi_tables.rs", "SP_TINY_CL", "cl", "f64", "The coefficients of as_sinpipid near that zero.", 2),
  t("sinpi_tables.rs", "SP_C", "c", "f64", "The cosine coefficients of as_sinpipid.", 22),
  t("sinpi_tables.rs", "SP_S", "s", "f64", "The sine coefficients of as_sinpipid.", 1),
  t("sinpi_tables.rs", "SPA_C", "c", "f64", "The cosine coefficients of as_sinpipid_accurate.", 23),
  t("sinpi_tables.rs", "SPA_S", "s", "f64", "The sine coefficients of as_sinpipid_accurate.", 2),
  t("asym_tables.rs", "AA_C_LARGE", "c", "f64", "The coefficients of as_lgamma_asym_accurate for x >= 48.", 24),
  t("asym_tables.rs", "AA_C_MEDIUM", "c", "f64", "The coefficients of as_lgamma_asym_accurate for 14.5 <= x < 48.", 25),
  t("asym_tables.rs", "AA_C_SMALL", "c", "f64", "The coefficients of as_lgamma_asym_accurate for x < 14.5.", 26),
}
-- The expansions around the roots of lgamma at the negative arguments: x0 (a triple-double) and the polynomial c.
for i = 1, 17 do
  local file = i <= 9 and "root_tables_a.rs" or "root_tables_b.rs"
  tables[#tables + 1] = t(file, "X0_" .. i, "x0", "f64", "The center of the expansion " .. i .. " around a root of lgamma, as a triple-double.", i)
  tables[#tables + 1] = t(file, "ROOT_C_" .. i, "c", "f64", "The double-double coefficients of the expansion " .. i .. " around a root of lgamma.", i)
end
return { c = "lgamma/lgamma.c", tables = tables }
