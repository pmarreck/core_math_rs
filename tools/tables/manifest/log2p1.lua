-- The tables of cr_log2p1: the fast path (reciprocals, logarithms and the two polynomials), the polynomial
-- of the accurate path for small arguments with its exceptional cases, the arguments whose result is an
-- integer, and the double-double tables of the accurate path (written in log2p1.c itself).
return {
  c = "log2p1/log2p1.c",
  tables = {
    { rust = "src/log2p1/tables.rs", name = "INVERSE", array = "_INVERSE", kind = "f64", doc = "`_INVERSE[i - 362]`, a 10-bit approximation of the reciprocal of the argument of the fast path, for the table index `i`." },
    { rust = "src/log2p1/tables.rs", name = "P", array = "P", kind = "f64", doc = "The degree-7 polynomial approximating log(1+x) for |x| < 0.00212097167968735 (the fast path, `p_1`)." },
    { rust = "src/log2p1/tables.rs", name = "PA", array = "Pa", kind = "f64", doc = "The degree-11 polynomial approximating log(1+x) for |x| < 0.03125 (the fast path for small arguments, `p_1a`)." },
    { rust = "src/log2p1/tables.rs", name = "PACC", array = "Pacc", kind = "f64", doc = "The degree-17 polynomial approximating log2p1(x) for |x| <= 2^-5 (the accurate path for small arguments)." },
    { rust = "src/log2p1/tables.rs", name = "T", array = "T", kind = "f64", doc = "`T[e]` is 2^(e+1) - 1, the one argument in [2^e, 2^(e+1)) whose result is exact." },
    { rust = "src/log2p1/log_tables.rs", name = "LOG_INV", array = "_LOG_INV", kind = "f64", doc = "`_LOG_INV[i - 362]`, the logarithm of the reciprocal of the table `_INVERSE` as two doubles." },
    { rust = "src/log2p1/exceptions.rs", name = "EXCEPTIONS", array = "exceptions", kind = "f64", doc = "The exceptional cases of the accurate path for small arguments: `(x, h)` with `h` the result rounded to nearest, sorted by `x`." },
    { rust = "src/log2p1/exceptions_rnd.rs", name = "EXCEPTIONS_RND", array = "exceptions_rnd", kind = "int:i8", doc = "For each exceptional case, 0 if the result is exact, -1 if the exact result is below `h` and +1 if it is above." },
    { rust = "src/log2p1/dint_tables.rs", name = "INVERSE_2", array = "_INVERSE_2", kind = "dint", doc = "`_INVERSE_2[128 + i]` of the C is an approximation of `1/(1 + i/2^8)`." },
    { rust = "src/log2p1/dint_tables.rs", name = "P_2", array = "P_2", kind = "dint", doc = "The polynomial of the second iteration of the accurate path (`p_2`)." },
    { rust = "src/log2p1/dint_log_tables.rs", name = "LOG_INV_2", array = "_LOG_INV_2", kind = "dint", doc = "`_LOG_INV_2[128 + i]` of the C is an approximation of `-log(1/(1 + i/2^8))`." },
  },
}
