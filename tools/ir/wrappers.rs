// Appended only to a test copy of lib.rs. Public Rust functions keep the
// optimized monomorphizations in the emitted IR without changing visibility
// of any helper, disabling forbid(unsafe_code), or exporting a C symbol.
use rounding::{
    proof_decide_exact as decide_exact, proof_scaled as round_scaled, round_div, round_pair,
    round_pair_scaled, round_pair_scaled_fast, round_product, round_sum, step, step32,
};
use sinpi::scaled_test;

macro_rules! wrapper {
    ($name:ident, $operation:ident, $mode:ty) => {
        #[inline(never)]
        pub fn $name(x: f64, y: f64) -> f64 {
            $operation::<$mode>(x, y)
        }
    };
}

wrapper!(sum_upward, round_sum, Upward);
wrapper!(sum_downward, round_sum, Downward);
wrapper!(sum_towardzero, round_sum, TowardZero);
wrapper!(product_upward, round_product, Upward);
wrapper!(product_downward, round_product, Downward);
wrapper!(product_towardzero, round_product, TowardZero);

#[inline(never)]
pub fn step_f64(s: f64, c: u8) -> f64 {
    step(s, c & 1 == 1, c & 2 == 2)
}

#[inline(never)]
pub fn step_f32(s: f32, c: u8) -> f64 {
    f64::from(step32(s, c & 1 == 1, c & 2 == 2))
}

// Keep the tag and payload separate, including zeros and NaNs. The payload
// on the None branch is initialized and the proof ignores it.
macro_rules! optional {
    ($name:ident, $operation:ident, $mode:ty) => {
        #[inline(never)]
        pub fn $name(x: f64, y: f64, z: f64) -> (bool, f64) {
            let v = $operation::<$mode>(x, y, z);
            (v.is_some(), v.unwrap_or(0.0))
        }
    };
}

optional!(pair_upward, round_pair, Upward);
optional!(pair_downward, round_pair, Downward);
optional!(pair_towardzero, round_pair, TowardZero);
optional!(pair_scaled_upward, round_pair_scaled, Upward);
optional!(pair_scaled_downward, round_pair_scaled, Downward);
optional!(pair_scaled_towardzero, round_pair_scaled, TowardZero);
optional!(pair_scaled_fast_upward, round_pair_scaled_fast, Upward);
optional!(pair_scaled_fast_downward, round_pair_scaled_fast, Downward);
optional!(pair_scaled_fast_towardzero, round_pair_scaled_fast, TowardZero);
optional!(decide_upward, decide_exact, Upward);
optional!(decide_downward, decide_exact, Downward);
optional!(decide_towardzero, decide_exact, TowardZero);
optional!(test_upward, scaled_test, Upward);
optional!(test_downward, scaled_test, Downward);
optional!(test_towardzero, scaled_test, TowardZero);
macro_rules! scale {
    ($name:ident, $mode:ty) => {
        #[inline(never)]
        pub fn $name(negative: bool, m: u128, e: i64) -> (f64, Status) {
            round_scaled::<$mode>(negative, m, e)
        }
    };
}
scale!(scale_upward, Upward);
scale!(scale_downward, Downward);
scale!(scale_towardzero, TowardZero);

wrapper!(div_upward, round_div, Upward);
wrapper!(div_downward, round_div, Downward);
wrapper!(div_towardzero, round_div, TowardZero);

macro_rules! branches {
    ($mode:ty, $far:ident, $tiny:ident, $cube:ident, $root:ident) => {
        #[inline(never)]
        pub fn $far(x: f64, y: f64) -> f64 {
            hypot::far::<$mode>(x, y)
        }
        #[inline(never)]
        pub fn $tiny(x: f64) -> (f64, f64) {
            sincos::tiny::<$mode>(x)
        }
        #[inline(never)]
        pub fn $cube(x: f64, y: f64) -> (f64, u8) {
            match cbrt::fast_sum::<$mode>(x, y) {
                None => (0.0, 0),
                Some(v) => (v, 1 + u8::from(cbrt::first_test(x, v, y, 0.0).1)),
            }
        }
        #[inline(never)]
        pub fn $root(x: f64, y: f64) -> (f64, u8) {
            let v = rsqrt::fast_sum::<$mode>(x, y).0;
            (v.unwrap_or(0.0), u8::from(v.is_some()))
        }
    };
}
branches!(Upward, far_upward, tiny_upward, cube_upward, root_upward);
branches!(Downward, far_downward, tiny_downward, cube_downward, root_downward);
branches!(TowardZero, far_towardzero, tiny_towardzero, cube_towardzero, root_towardzero);
