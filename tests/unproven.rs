//! The functions whose accurate path can fail to prove its rounding (atan2
//! and pow) report it with an error instead of ending the program.
//!
//! The oracle check (tests/oracle) holds every such input of CORE-MATH's
//! worst-case files to the C, and the approximation to the C that finishes
//! its conversion. This file needs no oracle.

use core_math_rs::{RoundingUnproven, atan2, pow, try_atan2, try_pow};

/// atan2.wc of the pinned CORE-MATH: `0x1.8000000000003p-51,0x1.0000000000003p+0`,
/// one of the 25 inputs on which the C gives up.
const UNPROVEN_Y: u64 = 0x3cc8_0000_0000_0003;
const UNPROVEN_X: u64 = 0x3ff0_0000_0000_0003;

#[test]
fn atan2_reports_an_input_it_cannot_round() {
    let (y, x) = (f64::from_bits(UNPROVEN_Y), f64::from_bits(UNPROVEN_X));
    let error = try_atan2(y, x).expect_err("CORE-MATH gives up on this input");
    let approximation = error.approximation();
    // The total form returns the same approximation.
    assert_eq!(atan2(y, x).to_bits(), approximation.to_bits());
    // atan(t) = t - t^3/3 + ...: for t = y/x near 2^-50 the cubic term is far
    // below an ulp, so the result is within one ulp of the quotient.
    let quotient = y / x;
    let ulps = (approximation.to_bits() as i64 - quotient.to_bits() as i64).abs();
    assert!(
        ulps <= 1,
        "{approximation:e} is {ulps} ulps from y/x = {quotient:e}"
    );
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

#[test]
fn the_error_is_a_standard_error_that_names_the_approximation() {
    let (y, x) = (f64::from_bits(UNPROVEN_Y), f64::from_bits(UNPROVEN_X));
    let error: RoundingUnproven = try_atan2(y, x).unwrap_err();
    let message = error.to_string();
    assert!(
        message.contains(&format!("{:e}", error.approximation())),
        "the message should name the approximation: {message}"
    );
    let _: &dyn std::error::Error = &error;
}
