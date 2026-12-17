//! What is particular to each function: where the C changes branch, where the
//! results change character, and where the random inputs should go.

mod atrigpi;
mod gamma;
mod logp1;
mod round2;

use super::extras::{
    acos_extra, acosh_extra, asin_extra, asinh_extra, atan2_extra, atanh_extra, cbrt_extra,
    cosh_extra, erf_extra, erfc_extra, exp_range, exp2_extra, exp10_extra, expm1_extra,
    log1p_extra, log10_extra, near_one, none, pow_extra, rsqrt_extra, sinh_extra, tan_extra,
    tanh_extra, trig_extra, trigpi_extra,
};
use super::{Case, Port};
use atrigpi::ATRIGPI_CASES;
use core_math_rs::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, cospi, erf, erfc, exp, exp2,
    exp10, expm1, log, log1p, log2, log10, pow, rsqrt, sin, sinh, sinpi, tan, tanh, tanpi,
    try_atan2, try_pow,
};
use gamma::GAMMA_CASES;
use round2::later_cases;
use std::f64::consts::PI;

pub const CASES: [Case; 29] = [
    Case {
        name: "atan",
        port: Port::One(atan),
        thresholds: &[
            0x3f7b_21c4_75e6_362a,
            0x3e40_0000_0000_0000,
            0x4062_ded8_e34a_9035,
            0x434d_0296_7c31_cdb5,
        ],
        positive: false,
        exponents: (0x3c0, 0x440),
        interval: (-200.0, 200.0),
        extra: none,
    },
    Case {
        name: "log2",
        port: Port::One(log2),
        thresholds: &[0x3ff0_0000_0000_0000, 0x3fe0_0000_0000_0000],
        positive: true,
        exponents: (0, 0x7fe),
        interval: (0.0, 4.0),
        extra: near_one,
    },
    Case {
        name: "exp",
        port: Port::One(exp),
        thresholds: &[
            0x3c90_0000_0000_0000,
            0x4086_2e42_fefa_39f0,
            0x4087_4910_d52d_3052,
            0x4086_232b_dd7a_bcd2,
        ],
        positive: false,
        exponents: (0x3b0, 0x409),
        interval: (-745.2, 709.8),
        extra: exp_range,
    },
    Case {
        name: "acos",
        port: Port::One(acos),
        // 0.5, 1, 2^-15 and the C's |x| < 2^-54-ish cutoff bits (acos.c).
        thresholds: &[
            0x3fe0_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x3f00_0000_0000_0000,
            0x3c8c_b3b3_8697_47f4,
        ],
        positive: false,
        exponents: (0x380, 0x3ff),
        interval: (-1.0, 1.0),
        extra: acos_extra,
    },
    Case {
        name: "asin",
        port: Port::One(asin),
        // 0.5, 1 and the C's tiny-argument cutoff (asin.c, ax < 0x7cae26e892247dec).
        thresholds: &[
            0x3fe0_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x3e57_1374_4912_3ef6,
            0x3e57_1374_4912_3ef7,
        ],
        positive: false,
        exponents: (0x380, 0x3ff),
        interval: (-1.0, 1.0),
        extra: asin_extra,
    },
    Case {
        name: "atan2",
        port: Port::TryTwo(try_atan2, atan2),
        // The arguments of CORE-MATH's check of the special values are all
        // in the special values of the harness; here the one boundary of the
        // C: exponents that differ by 53 (atan2.c, dxy >= 53 << 52), covered by
        // `atan2_extra`, and the one cutoff of the exactness checks.
        thresholds: &[0x3e40_0000_0000_0000, 0x3980_0000_0000_0000],
        positive: false,
        // Exponents within about 2^-31 .. 2^31 of 1: the pairs are mostly
        // closer than 53 binades, so the fast path and the table index are
        // exercised.
        exponents: (0x3e0, 0x420),
        interval: (-200.0, 200.0),
        extra: atan2_extra,
    },
    Case {
        name: "sinh",
        port: Port::One(sinh),
        // 1/4, the cutoff of the polynomial, the end of the small range, 5,
        // the cutoff of exp(-|x|), 31.4, and the overflow limit (sinh.c).
        thresholds: &[
            0x3fd0_0000_0000_0000,
            0x3e57_1374_4912_3ef7,
            0x4014_0000_0000_0000,
            0x4042_5e4f_7b27_37fa,
            0x403f_6666_6666_6666,
            0x4086_33ce_8fb9_f87d,
        ],
        positive: false,
        exponents: (0x3d0, 0x409),
        interval: (-40.0, 40.0),
        extra: sinh_extra,
    },
    Case {
        name: "cosh",
        port: Port::One(cosh),
        // 1/8, 2^-26, 5, the cutoff of exp(-|x|), 31.4, and the overflow limit (cosh.c).
        thresholds: &[
            0x3fc0_0000_0000_0000,
            0x3e50_0000_0000_0000,
            0x4014_0000_0000_0000,
            0x4042_5e4f_7b27_37fa,
            0x403f_6666_6666_6666,
            0x4086_33ce_8fb9_f87d,
        ],
        positive: false,
        exponents: (0x3d0, 0x409),
        interval: (-40.0, 40.0),
        extra: cosh_extra,
    },
    Case {
        name: "tanh",
        port: Port::One(tanh),
        // 1/4, the end of the tiny range, 3.683, and where tanh rounds to 1 (tanh.c).
        thresholds: &[
            0x3fd0_0000_0000_0000,
            0x3e4d_12ed_0af1_a27f,
            0x400d_76c8_b439_5810,
            0x4033_0fc1_931f_09ca,
        ],
        positive: false,
        exponents: (0x3d0, 0x405),
        interval: (-8.0, 8.0),
        extra: tanh_extra,
    },
    Case {
        name: "atanh",
        port: Port::One(atanh),
        // 1, 1/4 and the cutoff of the tiny range (atanh.c).
        thresholds: &[
            0x3ff0_0000_0000_0000,
            0x3fd0_0000_0000_0000,
            0x3e4d_12ed_0af1_a27f,
        ],
        positive: false,
        exponents: (0x3d0, 0x3fe),
        interval: (-1.0, 1.0),
        extra: atanh_extra,
    },
    Case {
        name: "asinh",
        port: Port::One(asinh),
        // 0x1.bp-4, the tiny cutoff, 0x1.3p-6, 2^-12, 0x1.ap-26, 1/4, 1, 2^26 and 2^52 (asinh.c).
        thresholds: &[
            0x3fbb_0000_0000_0000,
            0x3e57_1374_4912_3ef7,
            0x3f93_0000_0000_0000,
            0x3f30_0000_0000_0000,
            0x3e5a_0000_0000_0000,
            0x3fd0_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x4190_0000_0000_0000,
            0x4330_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x3d0, 0x440),
        interval: (-4.0, 4.0),
        extra: asinh_extra,
    },
    Case {
        name: "acosh",
        port: Port::One(acosh),
        // 1, the ends of each range of the C, 2^26 and 2^52 (acosh.c).
        thresholds: &[
            0x3ff0_0000_0000_0000,
            0x3ff1_e83e_425a_ee63,
            0x405b_f000_0000_0000,
            0x4087_1000_0000_0000,
            0x40e0_1000_0000_0000,
            0x41ea_0000_0000_0000,
            0x4190_0000_0000_0000,
            0x4330_0000_0000_0000,
        ],
        positive: true,
        exponents: (0x3ff, 0x440),
        interval: (1.0, 4.0),
        extra: acosh_extra,
    },
    Case {
        name: "log",
        port: Port::One(log),
        // 1-1/512 and 1+1/512 (cr_log_tiny), 1, the sqrt(2) cutoff of cr_log_fast and its tight-error argument 0x1.71f7c59ede8ep+125 (log.c).
        thresholds: &[
            0x3feff00000000000,
            0x3ff0080000000000,
            0x3ff0000000000000,
            0x3ff6a09e667f3bcd,
            0x47c7_1f7c_59ed_e8e0,
        ],
        positive: true,
        exponents: (0, 0x7fe),
        interval: (0.0, 4.0),
        extra: near_one,
    },
    Case {
        name: "log10",
        port: Port::One(log10),
        // 10^0 .. 10^22, the sqrt(2) cutoff of cr_log10_fast, and its tight-error argument 0x1.8301ae420f027p+864 (log10.c).
        thresholds: &[
            0x3ff0000000000000,
            0x4024000000000000,
            0x4059000000000000,
            0x408f400000000000,
            0x40c3880000000000,
            0x40f86a0000000000,
            0x412e848000000000,
            0x416312d000000000,
            0x4197d78400000000,
            0x41cdcd6500000000,
            0x4202a05f20000000,
            0x42374876e8000000,
            0x426d1a94a2000000,
            0x42a2309ce5400000,
            0x42d6bcc41e900000,
            0x430c6bf526340000,
            0x4341c37937e08000,
            0x4376345785d8a000,
            0x43abc16d674ec800,
            0x43e158e460913d00,
            0x4415af1d78b58c40,
            0x444b1ae4d6e2ef50,
            0x4480f0cf064dd592,
            0x3ff6a09e667f3bcd,
            0x75f8301ae420f027,
        ],
        positive: true,
        exponents: (0, 0x7fe),
        interval: (0.0, 4.0),
        extra: log10_extra,
    },
    Case {
        name: "erf",
        port: Port::One(erf),
        // 2^-61 (tiny), 1/16 and 1/8 (the polynomial pieces), the cutoff where erf rounds to 1, and the five exceptional cases of cr_erf_accurate (erf.c). The exceptional cases of cr_erf_accurate_tiny are in erf_extra.
        thresholds: &[
            0x3c20000000000000,
            0x3fb0000000000000,
            0x3fc0000000000000,
            0x4017afb48dc96626,
            0x3febc466342a2296,
            0x3ff589bbd3ae5489,
            0x3fff9a4a209ca0e4,
            0x4006c196b0b4ae04,
            0x3fefd5d9d8c9ef66,
        ],
        positive: false,
        exponents: (0x380, 0x402),
        interval: (-4.16, 4.16),
        extra: erf_extra,
    },
    Case {
        name: "erfc",
        port: Port::One(erfc),
        // erfc.c: the cutoffs where erfc rounds to 1, 2, and 0; THRESHOLD1, 0x1.e861fbb24c00ap-2 (the 1/2 of erf), the end of cr_erfc_fast's asymptotic range, the three cutoffs of the asymptotic paths and the special subnormal case. The exceptional cases are in erfc_extra.
        thresholds: &[
            0xc017744f8f74e94b,
            0xbc9c5bf891b4ef6a,
            0x3c8c5bf891b4ef6a,
            0x403b39dc41e48bfd,
            0x400713786d9c7c09,
            0x3fde861fbb24c00a,
            0x3ffb59ffb450828c,
            0x4039db1bb14e15ca,
            0x403a8b12fc6e4892,
            0x403a8f7bfbd15495,
            0x3fb0000000000000,
            0x3c20000000000000,
        ],
        positive: false,
        exponents: (0x3b0, 0x404),
        interval: (-5.0, 5.0),
        extra: erfc_extra,
    },
    Case {
        name: "sin",
        port: Port::One(sin),
        // 2^-26 (tiny arguments), 2^-16 (small accurate path) and 2^31 (Payne-Hanek reduction), sin.c.
        thresholds: &[0x3e50000000000000, 0x3ef0000000000000, 0x41e0000000000000],
        positive: false,
        exponents: (0x3e0, 0x420),
        interval: (-PI, PI),
        extra: trig_extra,
    },
    Case {
        name: "cos",
        port: Port::One(cos),
        // 2^-27 (cos rounds to 1), 2^31 (Payne-Hanek reduction) and the four arguments of its table of exceptions (cos.c).
        thresholds: &[
            0x3e40000000000000,
            0x41e0000000000000,
            0x3e88000000000009,
            0x3e98000000000024,
            0x3ea8000000000090,
            0x3eb20000000000f3,
        ],
        positive: false,
        exponents: (0x3e0, 0x420),
        interval: (-PI, PI),
        extra: trig_extra,
    },
    Case {
        name: "tan",
        port: Port::One(tan),
        // The cutoff where tan(x) rounds to x, the start of the fast path's reduction, 2 pi, 2^52 (the two
        // reductions of the fast path), and the two arguments of the table of exceptions (tan.c).
        thresholds: &[
            0x3e4d12ed0af1a27e,
            0x3e57137449123ef6,
            0x401921fb54442d17,
            0x4330000000000000,
            0x3e9dffffffffff1f,
            0x3eadfffffffffc7c,
        ],
        positive: false,
        exponents: (0x3e0, 0x420),
        interval: (-PI, PI),
        extra: tan_extra,
    },
    Case {
        name: "pow",
        port: Port::TryTwo(try_pow, pow),
        // 0.5, 1, 2, 34 (the exponents of exact_pow), sqrt(2) and 1/sqrt(2) (the pivot of the logarithm), 2^-969
        // and 2^1014 (the exponents where the fast path gives up), 2^53 (the parity of y), and the limits
        // of exp_1 (RHO0, RHO1, RHO2, RHO3 of pow.c, as the bits of the doubles).
        thresholds: &[
            0x3fe0_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x4000_0000_0000_0000,
            0x4041_0000_0000_0000,
            0x3ff6_a09e_667f_3bcd,
            0x3fe6_a09e_667f_3bcd,
            0x0360_0000_0000_0000,
            0x7f50_0000_0000_0000,
            0x4340_0000_0000_0000,
            0x4087_4910_ee4e_8a27,
            0x4084_83b8_cca4_21af,
            0x4086_2e42_e709_a95b,
            0x4086_2e43_16ea_5df9,
        ],
        positive: false,
        // x and y of exponents within 2^-31 .. 2^31 of 1.
        exponents: (0x3e0, 0x420),
        interval: (-20.0, 20.0),
        extra: pow_extra,
    },
    Case {
        name: "exp2",
        port: Port::One(exp2),
        // 1022 (the least normal result: 0xc08ff00000000000 is -1022), 1024 (overflow), -1075 (underflow, half the least subnormal), -1024 (the subnormal branch's other end), and the C's tiny cutoff (exp2.c).
        thresholds: &[
            0x4090_0000_0000_0000,
            0xc08f_f000_0000_0000,
            0xc090_cc00_0000_0000,
            0xc090_0000_0000_0000,
            0x3c97_1547_652b_82fe,
            0x3ca7_1547_652b_82fd,
        ],
        positive: false,
        exponents: (0x3b0, 0x40a),
        interval: (-1076.0, 1025.0),
        extra: exp2_extra,
    },
    Case {
        name: "exp10",
        port: Port::One(exp10),
        // 0x1.34413509f79fep+8 (the largest argument that does not overflow), -0x1.33a7146f72a42p+8 (the least argument with a normal result: the subnormal branch below it), -0x1.439b746e36b52p+8 (underflow to zero or the least subnormal), the C's tiny cutoff, and the exact powers of ten (0 to 22, in the special values) (exp10.c).
        thresholds: &[
            0x4073_4413_509f_79fe,
            0xc073_3a71_46f7_2a42,
            0xc074_39b7_46e3_6b52,
            0x3c7b_cb7b_1526_e50e,
        ],
        positive: false,
        exponents: (0x3b0, 0x408),
        interval: (-324.0, 309.0),
        extra: exp10_extra,
    },
    Case {
        name: "expm1",
        port: Port::One(expm1),
        // 2^-53 (the C's tiny cutoff), 0.25 (the other fast path), the overflow limit 0x1.62e42fefa39fp+9, and the two limits of the saturation toward -1: -0x1.25e4f7b2737fap+5 and -0x1.2b708872320e2p+5 (expm1.c). The exceptional cases of the accurate path are in the worst cases.
        thresholds: &[
            0x3ca0_0000_0000_0000,
            0x3fd0_0000_0000_0000,
            0x4086_2e42_fefa_39f0,
            0xc042_5e4f_7b27_37fa,
            0xc042_b708_8723_20e2,
        ],
        positive: false,
        exponents: (0x000, 0x409),
        interval: (-40.0, 710.0),
        extra: expm1_extra,
    },
    Case {
        name: "cbrt",
        port: Port::One(cbrt),
        // 1, 8 (exact cubes), the two arguments of round-to-nearest the C special-cases (cbrt.c,
        // 0x1.9b78223aa307cp+1 and 0x1.a202bfc89ddffp+2) and the seven of its list for the directed
        // modes (wlist).
        thresholds: &[
            0x3ff0_0000_0000_0000,
            0x4020_0000_0000_0000,
            0x4009_b782_23aa_307c,
            0x401a_202b_fc89_ddff,
            0x3ff3_a9cc_d7f0_22db,
            0x3ff7_845d_2faa_c6fe,
            0x3ffd_1ef8_1cbb_be71,
            0x4000_a201_4f62_987c,
            0x400f_e18a_044a_5501,
            0x401a_6bb8_c803_147b,
            0x401a_c853_8a03_1cbd,
        ],
        positive: false,
        exponents: (0, 0x7fe),
        interval: (-10.0, 10.0),
        extra: cbrt_extra,
    },
    Case {
        name: "rsqrt",
        port: Port::One(rsqrt),
        // 1, 4 and 1/4 (powers of 4, with exact results), the exponents where the C changes the way it
        // forms r (2^-1022, the least normal, and 2^1022 and 2^1023, from 0x7fd on), and the largest
        // subnormal (rsqrt.c, as_rsqrt_refine normalizes it).
        thresholds: &[
            0x3ff0_0000_0000_0000,
            0x4010_0000_0000_0000,
            0x3fd0_0000_0000_0000,
            0x0010_0000_0000_0000,
            0x000f_ffff_ffff_ffff,
            0x7fd0_0000_0000_0000,
            0x7fe0_0000_0000_0000,
        ],
        positive: true,
        exponents: (0, 0x7fe),
        interval: (0.0, 16.0),
        extra: rsqrt_extra,
    },
    Case {
        name: "log1p",
        port: Port::One(log1p),
        // The branches of cr_log1p (log1p.c, as the bits of x): 2^-53 (tiny), 2^-12 and 0x1.19bp-21 (the
        // polynomials), 0.0625 (the table path), 1, -1, -0.5 and 2^-10 (the accurate path's branches),
        // 2^53 and 2^106 (where 1+x stops being split).
        thresholds: &[
            0x3ca0_0000_0000_0000,
            0x3f30_0000_0000_0000,
            0x3ea1_9b00_0000_0000,
            0x3fb0_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x3fe0_0000_0000_0000,
            0x3f50_0000_0000_0000,
            0x4340_0000_0000_0000,
            0x4690_0000_0000_0000,
            0x0010_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x380, 0x440),
        interval: (-1.0, 8.0),
        extra: log1p_extra,
    },
    Case {
        name: "sinpi",
        port: Port::One(sinpi),
        // 2^-54 (the tiny range), 2^-960 (its scaled range), 0x1.2p-5 (the small accurate path), 2^41
        // (where the reduction leaves no integer part) and 2^52 (where every argument is an integer), sinpi.c.
        thresholds: &[
            0x3c90_0000_0000_0000,
            0x03f0_0000_0000_0000,
            0x3fa2_0000_0000_0000,
            0x4280_0000_0000_0000,
            0x4330_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x3b0, 0x436),
        interval: (-4.0, 4.0),
        extra: trigpi_extra,
    },
    Case {
        name: "cospi",
        port: Port::One(cospi),
        // 2^-12 (the small range), the cutoff below which cospi rounds to 1 - 2^-55, 2^41 (where the reduction
        // leaves no integer part), 2^52 (where every argument is an integer) and 2^53, cospi.c.
        thresholds: &[
            0x3f30_0000_0000_0000,
            0x3e2c_cf64_29be_6621,
            0x4280_0000_0000_0000,
            0x4330_0000_0000_0000,
            0x4340_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x3b0, 0x436),
        interval: (-4.0, 4.0),
        extra: trigpi_extra,
    },
    Case {
        name: "tanpi",
        port: Port::One(tanpi),
        // 2^-916 and 2^-53 (the scaled and the tiny ranges), 2^-12 (the small range), 2^46 (where the reduction
        // leaves no integer part), 2^50 and 2^53 (where every argument is a multiple of 1/4, and an integer), tanpi.c.
        thresholds: &[
            0x06b0_0000_0000_0000,
            0x3ca0_0000_0000_0000,
            0x3f30_0000_0000_0000,
            0x42d0_0000_0000_0000,
            0x4310_0000_0000_0000,
            0x4340_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x3b0, 0x436),
        interval: (-4.0, 4.0),
        extra: trigpi_extra,
    },
];

/// The case of the function `name`.
pub fn case_named(name: &str) -> &'static Case {
    CASES
        .iter()
        .chain(later_cases())
        .chain(ATRIGPI_CASES.iter())
        .chain(GAMMA_CASES.iter())
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("tests/oracle/cases.rs has no case for {name}"))
}
