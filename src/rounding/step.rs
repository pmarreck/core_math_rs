//! The last step of a directed result, without a branch.
//!
//! A directed result is the round-to-nearest result `s` or its neighbor on one
//! side, and which of the three it is depends on the sign of the rounding
//! error, which is as good as random in the arithmetic of a function. A
//! branch on it is mispredicted about half the time, and each misprediction
//! waits for the error's whole dependency chain (a fused multiply-add or two
//! subtractions) before it can restart: in `sinf` the eleven directed
//! operations cost about 650 cycles a call that way, against 18 in
//! round-to-nearest. The functions here add a step to the bits of `s` that
//! is zero, one or minus one (and the jump from a zero to the least
//! subnormal), computed with arithmetic only, so there is no branch to
//! mispredict. They return exactly what the code they replace returned
//! (`if up { next_up(s) } else if down { next_down(s) } else { s }`), for every
//! `s` and every pair of conditions: tests/proofs/step_f64.smt2 and
//! step_f32.smt2 state that for every bit pattern, and the tests below check
//! it against the branching form.

/// `2 * (c as u64) - 1` as a wrapping integer: +1 for a true `c`, -1 for a false one.
macro_rules! plus_minus {
    ($t:ty, $c:expr) => {
        <$t>::from($c).wrapping_shl(1).wrapping_sub(1)
    };
}

/// A step of the bits of `s` to the double after it toward positive infinity
/// (`next_up` of `rounding.rs`): +1 for a positive number, -1 for any other
/// (every comparison is false for a NaN, which steps down like a negative
/// number), and from a zero to the least subnormal.
#[inline(always)]
fn to_up(s: f64) -> u64 {
    let bits = s.to_bits();
    let step = plus_minus!(u64, s > 0.0);
    let zero = u64::from(s == 0.0).wrapping_neg();
    step & !zero | 1u64.wrapping_sub(bits) & zero
}

/// A step of the bits of `s` to the double after it toward negative infinity
/// (`-next_up(-s)`): -1 for a positive number, +1 for a negative one, and
/// from a zero to minus the least subnormal. (Negating changes the bits by
/// adding 2^63, and the step does not carry out of the sign bit.)
#[inline(always)]
fn to_down(s: f64) -> u64 {
    let bits = s.to_bits();
    let step = plus_minus!(u64, s < 0.0);
    let zero = u64::from(s == 0.0).wrapping_neg();
    step & !zero | (1u64 << 63 | 1).wrapping_sub(bits) & zero
}

/// `s`, or the double after it toward positive infinity when `up`, or the one
/// toward negative infinity when `down` and not `up`.
#[inline(always)]
pub(crate) fn step(s: f64, up: bool, down: bool) -> f64 {
    let up_step = u64::from(up).wrapping_neg() & to_up(s);
    let down_step = u64::from(down & !up).wrapping_neg() & to_down(s);
    f64::from_bits(s.to_bits().wrapping_add(up_step | down_step))
}

/// [`to_up`] for a float.
#[inline(always)]
fn to_up32(s: f32) -> u32 {
    let bits = s.to_bits();
    let step = plus_minus!(u32, s > 0.0);
    let zero = u32::from(s == 0.0).wrapping_neg();
    step & !zero | 1u32.wrapping_sub(bits) & zero
}

/// [`to_down`] for a float.
#[inline(always)]
fn to_down32(s: f32) -> u32 {
    let bits = s.to_bits();
    let step = plus_minus!(u32, s < 0.0);
    let zero = u32::from(s == 0.0).wrapping_neg();
    step & !zero | (1u32 << 31 | 1).wrapping_sub(bits) & zero
}

/// [`step`] for a float: the code it replaces is
/// `if up { next_up32(s) } else if down { next_down32(s) } else { s }`.
#[inline(always)]
pub(crate) fn step32(s: f32, up: bool, down: bool) -> f32 {
    let up_step = u32::from(up).wrapping_neg() & to_up32(s);
    let down_step = u32::from(down & !up).wrapping_neg() & to_down32(s);
    f32::from_bits(s.to_bits().wrapping_add(up_step | down_step))
}

#[cfg(test)]
mod tests {
    use super::{step, step32};

    /// The code `step` replaces.
    fn branching(s: f64, up: bool, down: bool) -> f64 {
        let next_up = |s: f64| {
            if s == 0.0 {
                f64::from_bits(1)
            } else if s > 0.0 {
                f64::from_bits(s.to_bits() + 1)
            } else {
                f64::from_bits(s.to_bits() - 1)
            }
        };
        if up {
            next_up(s)
        } else if down {
            -next_up(-s)
        } else {
            s
        }
    }

    fn branching32(s: f32, up: bool, down: bool) -> f32 {
        let next_up = |s: f32| {
            if s == 0.0 {
                f32::from_bits(1)
            } else if s > 0.0 {
                f32::from_bits(s.to_bits() + 1)
            } else {
                f32::from_bits(s.to_bits() - 1)
            }
        };
        if up {
            next_up(s)
        } else if down {
            -next_up(-s)
        } else {
            s
        }
    }

    const CONDITIONS: [(bool, bool); 4] =
        [(false, false), (true, false), (false, true), (true, true)];

    /// Every 257th float (a stride coprime to 2^32, so every bit position takes both values) and
    /// the floats at the edges, NaNs and infinities included, with every pair of conditions;
    /// step_f32.smt2 states the equality for every float.
    #[test]
    fn step32_is_the_branching_code_on_a_spread_of_floats() {
        let edges = [
            0u32,
            1,
            0x007f_ffff,
            0x0080_0000,
            0x3f80_0000,
            0x7f7f_ffff,
            0x7f80_0000,
            0x7fc0_0000,
        ];
        for bits in edges.into_iter().chain((0..=u32::MAX).step_by(257)) {
            for sign in [0, 1 << 31] {
                let s = f32::from_bits(bits ^ sign);
                for (up, down) in CONDITIONS {
                    assert_eq!(
                        step32(s, up, down).to_bits(),
                        branching32(s, up, down).to_bits(),
                        "{:#010x} {up} {down}",
                        s.to_bits()
                    );
                }
            }
        }
    }

    /// The doubles at the edges and a spread of the rest.
    #[test]
    fn step_is_the_branching_code_on_edges_and_a_spread() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut cases = vec![
            0u64,
            1,
            2,
            0x000f_ffff_ffff_ffff,
            0x0010_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
            0x7ff0_0000_0000_0000,
            0x7ff8_0000_0000_0000,
        ];
        for _ in 0..200_000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            cases.push(state);
        }
        for bits in cases {
            for sign in [0, 1 << 63] {
                let s = f64::from_bits(bits ^ sign);
                for (up, down) in CONDITIONS {
                    assert_eq!(
                        step(s, up, down).to_bits(),
                        branching(s, up, down).to_bits(),
                        "{:#018x} {up} {down}",
                        s.to_bits()
                    );
                }
            }
        }
    }
}
