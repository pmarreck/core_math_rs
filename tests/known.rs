//! A few values that need no oracle: exact results and the special values.

use core_math_rs::{acosh, asinh, atan, atan2, atanh, cosh, exp, log2, sinh, tanh};

#[test]
fn exact_and_special_results() {
    assert_eq!(atan(0.0).to_bits(), 0);
    assert_eq!(atan(-0.0).to_bits(), (-0.0f64).to_bits());
    assert_eq!(atan(f64::INFINITY).to_bits(), 0x3ff9_21fb_5444_2d18);
    assert_eq!(atan(f64::NEG_INFINITY).to_bits(), 0xbff9_21fb_5444_2d18);
    assert_eq!(atan(1.0).to_bits(), 0x3fe9_21fb_5444_2d18);
    assert!(atan(f64::NAN).is_nan());

    assert_eq!(log2(1.0).to_bits(), 0);
    assert_eq!(log2(8.0), 3.0);
    assert_eq!(log2(0.25), -2.0);
    assert_eq!(log2(f64::from_bits(1)), -1074.0);
    assert_eq!(log2(0.0), f64::NEG_INFINITY);
    assert_eq!(log2(-0.0), f64::NEG_INFINITY);
    assert_eq!(log2(f64::INFINITY), f64::INFINITY);
    assert!(log2(-1.0).is_nan());
    assert!(log2(f64::NAN).is_nan());

    assert_eq!(exp(0.0), 1.0);
    assert_eq!(exp(-0.0), 1.0);
    assert_eq!(exp(1.0).to_bits(), 0x4005_bf0a_8b14_5769);
    assert_eq!(exp(f64::NEG_INFINITY).to_bits(), 0);
    assert_eq!(exp(f64::INFINITY), f64::INFINITY);
    assert_eq!(exp(710.0), f64::INFINITY);
    assert_eq!(exp(-746.0).to_bits(), 0);
    assert!(exp(f64::NAN).is_nan());
    assert_eq!(atan2(0.0, 1.0).to_bits(), 0);
    assert_eq!(atan2(-0.0, 1.0).to_bits(), (-0.0f64).to_bits());
    assert_eq!(atan2(1.0, 0.0).to_bits(), 0x3ff9_21fb_5444_2d18);
    assert_eq!(atan2(-1.0, 0.0).to_bits(), 0xbff9_21fb_5444_2d18);
    assert_eq!(atan2(0.0, -1.0).to_bits(), 0x4009_21fb_5444_2d18);
    assert_eq!(atan2(-0.0, -1.0).to_bits(), 0xc009_21fb_5444_2d18);
    assert_eq!(
        atan2(f64::INFINITY, f64::INFINITY).to_bits(),
        0x3fe9_21fb_5444_2d18
    );
    assert_eq!(atan2(1.0, 1.0).to_bits(), 0x3fe9_21fb_5444_2d18);
    assert!(atan2(f64::NAN, 1.0).is_nan());
    assert!(atan2(1.0, f64::NAN).is_nan());

    assert_eq!(sinh(0.0).to_bits(), 0);
    assert_eq!(sinh(-0.0).to_bits(), (-0.0f64).to_bits());
    assert_eq!(sinh(f64::INFINITY), f64::INFINITY);
    assert_eq!(sinh(f64::NEG_INFINITY), f64::NEG_INFINITY);
    assert_eq!(sinh(711.0), f64::INFINITY);
    assert!(sinh(f64::NAN).is_nan());
    assert_eq!(cosh(0.0), 1.0);
    assert_eq!(cosh(f64::NEG_INFINITY), f64::INFINITY);
    assert_eq!(cosh(-711.0), f64::INFINITY);
    assert!(cosh(f64::NAN).is_nan());
    assert_eq!(tanh(0.0).to_bits(), 0);
    assert_eq!(tanh(-0.0).to_bits(), (-0.0f64).to_bits());
    assert_eq!(tanh(f64::INFINITY), 1.0);
    assert_eq!(tanh(f64::NEG_INFINITY), -1.0);
    assert_eq!(tanh(100.0), 1.0);
    assert!(tanh(f64::NAN).is_nan());

    assert_eq!(atanh(0.0).to_bits(), 0);
    assert_eq!(atanh(1.0), f64::INFINITY);
    assert_eq!(atanh(-1.0), f64::NEG_INFINITY);
    assert!(atanh(1.5).is_nan());
    assert!(atanh(f64::NAN).is_nan());
    assert_eq!(asinh(0.0).to_bits(), 0);
    assert_eq!(asinh(f64::INFINITY), f64::INFINITY);
    assert_eq!(asinh(f64::NEG_INFINITY), f64::NEG_INFINITY);
    assert!(asinh(f64::NAN).is_nan());
    assert_eq!(acosh(1.0).to_bits(), 0);
    assert_eq!(acosh(f64::INFINITY), f64::INFINITY);
    assert!(acosh(0.5).is_nan());
    assert!(acosh(-1.0).is_nan());
    assert!(acosh(f64::NAN).is_nan());
}

/// The CORE-MATH lgamma regression (8ef826f5), its neighbors and the
/// central-interval dispatch cases. At 400 bits, both outward MPFR lgamma
/// bounds round to the same binary64 value in each requested mode. Every
/// result here is negative, so toward zero and upward agree.
#[test]
fn lgamma_central_interval() {
    use core_math_rs::{
        Downward, Nearest, Rounding, Status, TowardZero, Upward, lgamma, lgamma_r, lgamma_r_status,
        lgamma_r_with, lgamma_status, lgamma_with,
    };

    fn check<R: Rounding>(x: f64, bits: u64) {
        let expected = f64::from_bits(bits);
        assert_eq!(lgamma_with::<R>(x).to_bits(), bits);
        assert_eq!(lgamma_r_with::<R>(x), (expected, 1));
        assert_eq!(lgamma_status::<R>(x), (expected, Status::INEXACT));
        assert_eq!(lgamma_r_status::<R>(x), ((expected, 1), Status::INEXACT));
    }

    // Input, nearest, upward, downward.
    #[rustfmt::skip]
    let cases = [
        (0x3ff06200cb0ce567, 0xbf8b54cba7057a39, 0xbf8b54cba7057a39, 0xbf8b54cba7057a3a),
        (0x3ff06200cb0ce568, 0xbf8b54cba7057a7e, 0xbf8b54cba7057a7d, 0xbf8b54cba7057a7e),
        (0x3ff06200cb0ce569, 0xbf8b54cba7057ac3, 0xbf8b54cba7057ac2, 0xbf8b54cba7057ac3),
        (0x3ff062007c8b62bc, 0xbf8b54b6837202e5, 0xbf8b54b6837202e4, 0xbf8b54b6837202e5),
        (0x3ff062007c8b63cb, 0xbf8b54b683724bdd, 0xbf8b54b683724bdd, 0xbf8b54b683724bde),
        (0x3ff06c8147ae147a, 0xbf8e25fa59631652, 0xbf8e25fa59631651, 0xbf8e25fa59631652),
    ];
    for (input, nearest, upward, downward) in cases {
        let x = f64::from_bits(input);
        assert_eq!(lgamma(x).to_bits(), nearest);
        assert_eq!(lgamma_r(x), (f64::from_bits(nearest), 1));
        check::<Nearest>(x, nearest);
        check::<TowardZero>(x, upward);
        check::<Upward>(x, upward);
        check::<Downward>(x, downward);
    }
}
