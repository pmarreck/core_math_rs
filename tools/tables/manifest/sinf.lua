-- The tables of cr_sinf (binary32).
return {
  c = "binary32/sin/sinf.c",
  tables = {
    { rust = "src/sinf/tables.rs", name = "B", array = "b", kind = "f64", doc = "The coefficients of the cosine polynomial (`b` of `cr_sinf`)." },
    { rust = "src/sinf/tables.rs", name = "A", array = "a", kind = "f64", doc = "The coefficients of the sine polynomial (`a` of `cr_sinf`)." },
    { rust = "src/sinf/tables.rs", name = "TB", array = "tb", kind = "f64", doc = "The sines of the multiples of pi/16, 32 in all (`tb` of `cr_sinf`)." },
    { rust = "src/sinf/tables.rs", name = "IPI", array = "ipi", kind = "u64", doc = "The bits of 2/pi, 256 of them, as four 64-bit words, most significant first (`ipi` of `rbig`)." },
  },
}
