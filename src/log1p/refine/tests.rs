//! The accurate path of `log1p` against the C's, operation by operation.

use super::*;
use crate::rounding::{Downward, Nearest, TowardZero, Upward};

fn bits(s: &str) -> u64 {
    u64::from_str_radix(s, 16).unwrap()
}

/// The pair and the result of the accurate path in the mode numbered as in `pairs.txt`.
fn run(mode: u32, x: f64, a: f64) -> ((f64, f64), f64) {
    fn one<R: Rounding>(x: f64, a: f64) -> ((f64, f64), f64) {
        (refine_pair::<R>(x, a), as_log1p_refine::<R>(x, a))
    }
    match mode {
        0 => one::<Nearest>(x, a),
        1 => one::<Downward>(x, a),
        2 => one::<Upward>(x, a),
        _ => one::<TowardZero>(x, a),
    }
}

/// The double-double of the accurate path, bit for bit, in every mode, on the arguments of
/// `pairs.txt`: what the C computes under `fesetround`, with every operation rounded in the mode.
/// A pair that differs by one rounding anywhere in the path shows here, as a final result does only
/// where the exact value lies within about 2^-100 relative of a double.
#[test]
fn the_pair_of_every_mode_is_the_c_s() {
    let (mut rows, mut directed_differs) = (0, 0);
    for line in include_str!("pairs.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split(' ').collect();
        let (x, a) = (f64::from_bits(bits(f[0])), f64::from_bits(bits(f[1])));
        let mode: u32 = f[2].parse().unwrap();
        let ((h, l), r) = run(mode, x, a);
        let (eh, el, er) = (bits(f[3]), bits(f[4]), bits(f[5]));
        assert_eq!(h.to_bits(), eh, "ln22 of {line}");
        assert_eq!(l.to_bits(), el, "ln21 of {line}");
        assert_eq!(r.to_bits(), er, "result of {line}");
        rows += 1;
        if mode != 0 && (h, l) != refine_pair::<Nearest>(x, a) {
            directed_differs += 1;
        }
    }
    assert_eq!(rows, 4 * 96);
    // The rounding of the operations matters: most pairs of a directed mode are not the nearest one.
    assert!(directed_differs > 150, "{directed_differs}");
}

/// The digests (FNV-1a style, over the bits of `ln22`, `ln21` and the result, in order) of the C's
/// accurate path under `fesetround` on the 20000 arguments of `generated`, each with the `a` of the fast path and with that `a` perturbed by up to 2^-14 and 2^-4
/// (a farther table row and a larger reduced argument exercise more of the arithmetic), for the four modes in the
/// order of `pairs.txt`: `log1p-pair digest 20000` of `.evidence/audit-accurate/c-pair`, the pinned C
/// with one line patched to record the pair. A rounding done in the wrong mode anywhere in the path
/// changes a pair somewhere among them (the 96 rows above are the readable part).
const C_DIGESTS: [u64; 4] = [
    0xb5cb197e275d9d16,
    0x3e06601efef504f4,
    0x9175b327dc5a1b5e,
    0xafbc0083fc4ed81c,
];

/// An argument of the digest and the random word that perturbs its `a`: an exponent from -52 to 52, a
/// random significand, and for an exponent below zero a quarter of them negative (above -1); as the C's
/// generator makes them.
fn generated(state: &mut u64) -> (f64, u64) {
    let mut next = || {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let (r1, r2, r3) = (next(), next(), next());
    let e = (r1 % 105) as i64 - 52;
    let x = f64::from_bits(((1023 + e) as u64) << 52 | (r2 & ((1 << 52) - 1)));
    (if e < 0 && (r1 >> 32) & 3 == 0 { -x } else { x }, r3)
}

#[test]
fn the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s() {
    fn digest<R: Rounding>() -> u64 {
        let fold = |h: u64, v: f64| (h ^ v.to_bits()).wrapping_mul(0x100_0000_01b3);
        let mut state = 0x6c6f_6731_702d_7061_u64;
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for _ in 0..20_000 {
            let (x, r3) = generated(&mut state);
            let a0 = crate::log1p(x);
            let delta = ((r3 >> 11) as f64 / 9007199254740992.0 - 0.5) * 2f64.powi(-13);
            for a in [a0, a0 * (1.0 + delta), a0 * (1.0 + delta * 1024.0)] {
                let (high, low) = refine_pair::<R>(x, a);
                h = fold(fold(fold(h, high), low), as_log1p_refine::<R>(x, a));
            }
        }
        h
    }
    assert_eq!(
        [
            digest::<Nearest>(),
            digest::<Downward>(),
            digest::<Upward>(),
            digest::<TowardZero>()
        ],
        C_DIGESTS
    );
}

/// Operations of the accurate path that are exact on every input, so that their mode cannot show
/// (a control on them would pass): the products of two entries of `rt`, and the products of the
/// first two constants by the exponent `je`.
#[test]
fn some_operations_of_the_path_are_exact_for_every_input() {
    use crate::rounding::round_product;
    let exact = |a: f64, b: f64| round_product::<Upward>(a, b) == round_product::<Downward>(a, b);
    for i in 0..16 {
        for j in 0..16 {
            assert!(exact(RT[0][i], RT[1][j]), "rt0 {i} * rt1 {j}");
            assert!(exact(RT[2][i], RT[3][j]), "rt2 {i} * rt3 {j}");
        }
    }
    for je in -1074i64..=1024 {
        for c in [0x3fe62e42fefa4000u64, 0xbd48432a1b0e2800] {
            assert!(exact(b(c), je as f64), "constant {c:x} * {je}");
        }
    }
}

/// At x=0xbfdf69a75833b382, changing dh to nearest also changes the
/// fused residual. The two changes cancel before the final interval.
/// Check both components directly against log1p.c at the reduction.
#[test]
fn reduction_product_matches_c() {
    use crate::modefloat::f;
    fn pair<R: Rounding>() -> [u64; 2] {
        let rs = f::<R>(b(0x3fff81f820000000));
        let t = f(b(0x3fe04b2c53e6263f));
        let dt = f(round_sum::<R>(1.0, -1.0));
        let (h, l) = super::super::reduced_product(rs, t, dt);
        [h.v().to_bits(), l.v().to_bits()]
    }
    let upper = [0x3ff00b0052dbe363, 0xbc8dbcc080000000];
    let lower = [0x3ff00b0052dbe362, 0x3ca890cfe0000000];
    assert_eq!(pair::<Nearest>(), upper);
    assert_eq!(pair::<Upward>(), upper);
    assert_eq!(pair::<Downward>(), lower);
    assert_eq!(pair::<TowardZero>(), lower);
}

/// In particular, downward at 0xbfdf69a75833b382 the nearest fast
/// pair would skip refinement and give a seed one ulp above the C's.
#[test]
fn fast_bounds_match_c_in_every_mode() {
    fn parts<R: Rounding>(x: f64) -> [f64; 5] {
        let (h, l, eps) = super::super::approximate::<R>(x);
        let (lb, ub) = super::super::bounds::<R>(h, l, eps);
        [h, l, eps, lb, ub]
    }
    crate::rounding::tests::check_bounds(
        include_str!("fast.txt"),
        9,
        [
            parts::<Nearest>,
            parts::<Upward>,
            parts::<Downward>,
            parts::<TowardZero>,
        ],
    );
}
