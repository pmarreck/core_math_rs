use core_math_rs::{
    Downward, Status, Upward, exp, lgamma_r, lgamma_r_status, lgamma_r_with, pow, sin,
};

fn main() {
    assert_eq!(exp(0.0).to_bits(), 1.0f64.to_bits());
    assert_eq!(sin(-0.0).to_bits(), (-0.0f64).to_bits());
    assert_eq!(pow(2.0, 5.0).to_bits(), 32.0f64.to_bits());
    assert_eq!(lgamma_r(-0.5).1, -1);
    assert_eq!(lgamma_r_with::<Upward>(-1.5).1, 1);
    assert_eq!(
        lgamma_r_status::<Downward>(-0.0),
        ((f64::INFINITY, -1), Status::DIVIDE_BY_ZERO)
    );
}
