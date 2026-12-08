//! The functions whose accurate path can fail to prove its rounding (atan2
//! and pow) report it with an error instead of ending the program, but none
//! of the inputs known to make it fail is an error.
//!
//! The 25 inputs on which CORE-MATH's atan2 gives up are answered from a
//! table of results correctly rounded by MPFR (src/atan2/known.rs); the oracle
//! check (tests/oracle) holds the port to MPFR on every such input of
//! CORE-MATH's worst-case files, and a unit test of the crate compares the
//! whole table with MPFR in all four rounding modes. This file needs no
//! oracle.

use core_math_rs::{atan2, pow, try_atan2, try_pow};

/// atan2.wc of the pinned CORE-MATH: `0x1.8000000000003p-51,0x1.0000000000003p+0`,
/// the first of the 25 inputs on which the C gives up. It lies just below a
/// midpoint between two doubles: the correctly rounded result is the double
/// above, `0x3cc7ffffffffffff`, which the C's own conversion of its
/// approximation (`0x3cc7fffffffffffe`) misses.
const KNOWN_Y: u64 = 0x3cc8_0000_0000_0003;
const KNOWN_X: u64 = 0x3ff0_0000_0000_0003;
const KNOWN_RESULT: u64 = 0x3cc7_ffff_ffff_ffff;

/// The 18th of the 25: just above a double, decided in round-to-nearest.
const OTHER_Y: u64 = 0x3cf7_ffff_ffff_ffe8;
const OTHER_X: u64 = 0x3fef_ffff_ffff_ffd0;
const OTHER_RESULT: u64 = 0x3cf8_0000_0000_000c;

#[test]
fn atan2_rounds_the_inputs_its_c_gives_up_on() {
    for (y, x, result) in [
        (KNOWN_Y, KNOWN_X, KNOWN_RESULT),
        (OTHER_Y, OTHER_X, OTHER_RESULT),
    ] {
        let (y, x) = (f64::from_bits(y), f64::from_bits(x));
        assert_eq!(try_atan2(y, x).map(f64::to_bits), Ok(result));
        assert_eq!(atan2(y, x).to_bits(), result);
        // atan2(-y, x) = -atan2(y, x).
        assert_eq!(
            try_atan2(-y, x).map(f64::to_bits),
            Ok(result | 1 << 63),
            "y negated"
        );
        assert_eq!(atan2(-y, x).to_bits(), result | 1 << 63);
    }
}

#[test]
fn a_neighbor_of_a_known_input_is_not_an_error() {
    let (y, x) = (f64::from_bits(KNOWN_Y), f64::from_bits(KNOWN_X));
    for (y, x) in [
        (f64::from_bits(KNOWN_Y + 1), x),
        (y, f64::from_bits(KNOWN_X + 1)),
    ] {
        let result = try_atan2(y, x).expect("a neighbor of a known input is decided");
        let quotient = y / x;
        let ulps = (result.to_bits() as i64 - quotient.to_bits() as i64).abs();
        assert!(
            ulps <= 1,
            "{result:e} is {ulps} ulps from y/x = {quotient:e}"
        );
    }
}

#[test]
fn decided_inputs_return_the_correctly_rounded_result() {
    assert_eq!(
        try_atan2(1.0, 1.0).map(f64::to_bits),
        Ok(0x3fe9_21fb_5444_2d18)
    );
    assert_eq!(
        try_atan2(-0.0, -1.0).map(f64::to_bits),
        Ok(0xc009_21fb_5444_2d18)
    );
    assert!(try_atan2(f64::NAN, 1.0).unwrap().is_nan());
    assert_eq!(try_pow(2.0, 5.0), Ok(32.0));
    assert_eq!(try_pow(-2.0, 3.0), Ok(-8.0));
    assert_eq!(try_pow(0.0, -1.0), Ok(f64::INFINITY));
    assert!(try_pow(-1.5, 0.5).unwrap().is_nan());
    assert_eq!(pow(2.0, 0.5).to_bits(), 2.0f64.sqrt().to_bits());
}
