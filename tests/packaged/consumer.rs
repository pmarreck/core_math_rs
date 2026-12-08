use core_math_rs::{exp, pow, sin};

fn main() {
    assert_eq!(exp(0.0).to_bits(), 1.0f64.to_bits());
    assert_eq!(sin(-0.0).to_bits(), (-0.0f64).to_bits());
    assert_eq!(pow(2.0, 5.0).to_bits(), 32.0f64.to_bits());
}
