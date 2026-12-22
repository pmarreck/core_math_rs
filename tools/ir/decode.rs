
// Appended inside exact_fma in the isolated test build. Keep the full
// significand width, even though a finite input has only 53 significant bits.
#[inline(never)]
pub fn decoded_m(x: f64) -> u128 {
    value(x).m
}

#[inline(never)]
pub fn decoded_q(x: f64) -> i32 {
    value(x).q
}

#[inline(never)]
pub fn decoded_negative(x: f64) -> bool {
    value(x).negative
}
