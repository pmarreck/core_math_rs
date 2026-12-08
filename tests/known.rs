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
