-- The tables of cr_log10p1: the fast path (reciprocals, logarithms and the two polynomials), the polynomial
-- of the accurate path for small arguments with its exceptional cases, the arguments of the form 10^n - 1
-- (whose result is the integer n) and the double-double tables of the accurate path (in log10p1's dint.h).
return {
  c = "log10p1/log10p1.c",
  tables = {
    { rust = "src/log10p1/tables.rs", name = "INVERSE", array = "_INVERSE", kind = "f64", doc = "`_INVERSE[i - 362]`, a 10-bit approximation of the reciprocal of the argument of the fast path, for the table index `i`." },
    { rust = "src/log10p1/tables.rs", name = "P", array = "P", kind = "f64", doc = "The degree-7 polynomial approximating log(1+x) for |x| < 0.00212097167968735 (the fast path, `p_1`)." },
    { rust = "src/log10p1/tables.rs", name = "PA", array = "Pa", kind = "f64", doc = "The degree-11 polynomial approximating log(1+x) for |x| < 0.03125 (the fast path for small arguments, `p_1a`)." },
    { rust = "src/log10p1/tables.rs", name = "PACC", array = "Pacc", kind = "f64", doc = "The degree-17 polynomial approximating log10p1(x) for |x| <= 2^-5 (the accurate path for small arguments)." },
    { rust = "src/log10p1/tables.rs", name = "T", array = "T", nth = 2, kind = "f64", doc = "`T[e]` is the one argument 10^n - 1 in [2^e, 2^(e+1)), or 0 if there is none: the arguments whose result is exact." },
    { rust = "src/log10p1/tables.rs", name = "U", array = "U", kind = "int:i32", doc = "`U[e]` is the integer n such that `T[e]` is 10^n - 1, when `T[e]` is not zero." },
    { rust = "src/log10p1/log_tables.rs", name = "LOG_INV", array = "_LOG_INV", kind = "f64", doc = "`_LOG_INV[i - 362]`, the logarithm of the reciprocal of the table `_INVERSE` as two doubles." },
    { rust = "src/log10p1/exceptions.rs", name = "EXCEPTIONS", array = "exceptions", kind = "f64", doc = "The exceptional cases of the accurate path for small arguments: `(x, h)` with `h` the result rounded to nearest, sorted by `x`." },
    { rust = "src/log10p1/exceptions_rnd.rs", name = "EXCEPTIONS_RND", array = "exceptions_rnd", kind = "int:i8", doc = "For each exceptional case, 0 if the result is exact, -1 if the exact result is below `h` and +1 if it is above." },
    { rust = "src/log10p1/hard.rs", name = "HARD", array = "T", nth = 1, kind = "f64", doc = "The exceptional cases of the accurate path for large arguments: `(x, h, l)`, the result being `h + l`." },
    { c = "log10p1/dint.h", rust = "src/log10p1/dint_tables.rs", name = "INVERSE_2", array = "_INVERSE_2", kind = "dint", doc = "`_INVERSE_2[128 + i]` of the C is an approximation of `1/(1 + i/2^8)`." },
    { c = "log10p1/dint.h", rust = "src/log10p1/dint_tables.rs", name = "P_2", array = "P_2", kind = "dint", doc = "The polynomial of the second iteration of the accurate path (`p_2`)." },
    { c = "log10p1/dint.h", rust = "src/log10p1/dint_log_tables.rs", name = "LOG_INV_2", array = "_LOG_INV_2", kind = "dint", doc = "`_LOG_INV_2[128 + i]` of the C is an approximation of `-log(1/(1 + i/2^8))`." },
  },
}
