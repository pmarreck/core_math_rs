// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
//
// This file is part of the CORE-MATH project
// (https://core-math.gitlabpages.inria.fr/).
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//
// ExNative translated this file into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `eval_ps` is `evalPS` (tan.c lines 1473-1495), `eval_pc` is `evalPC` (lines 1497-1512) and `tan_accurate` is lines 2083-2244. The argument reduction is in accurate_reduce.rs. Rounding modes (`tan_with`): `tan_accurate` is generic over the mode; its integer arithmetic does not depend on it, and the C's two sums of the table of exceptions are `round_sum::<R>` (see dint.rs for `dint_tod`).

//! Correctly rounded tangent of a binary64 value: the accurate path.

use super::accurate_reduce::{reduce, reduce2};
use super::dint::{Dint, add_dint, dint_fromd, dint_tod, div_dint, mul_dint, mul_dint_21};
use super::dint_tables::MAGIC;
use super::tables::{PC, PS};
use super::tables_c::C;
use super::tables_s::S;
use crate::b;
use crate::rounding::{Rounding, round_sum};

/// `evalPS` of CORE-MATH: an approximation of sin2pi(X) for 0 <= X < 2^-11,
/// where `x2` approximates X^2; absolute error < 2^-132.999 and relative error
/// < 2^-124.648.
#[inline(always)]
fn eval_ps(x: &Dint, x2: &Dint) -> Dint {
    let mut y = mul_dint_21(x2, &PS[5]); // degree 11
    y = add_dint(&y, &PS[4]); // degree 9
    y = mul_dint(&y, x2);
    y = add_dint(&y, &PS[3]); // degree 7
    y = mul_dint(&y, x2);
    y = add_dint(&y, &PS[2]); // degree 5
    y = mul_dint(&y, x2);
    y = add_dint(&y, &PS[1]); // degree 3
    y = mul_dint(&y, x2);
    y = add_dint(&y, &PS[0]); // degree 1
    mul_dint(&y, x) // multiply by X
}

/// `evalPC` of CORE-MATH: an approximation of cos2pi(X) for 0 <= X < 2^-11,
/// where `x2` approximates X^2; absolute and relative error < 2^-125.999.
#[inline(always)]
fn eval_pc(x2: &Dint) -> Dint {
    let mut y = mul_dint_21(x2, &PC[5]); // degree 10
    y = add_dint(&y, &PC[4]); // degree 8
    y = mul_dint(&y, x2);
    y = add_dint(&y, &PC[3]); // degree 6
    y = mul_dint(&y, x2);
    y = add_dint(&y, &PC[2]); // degree 4
    y = mul_dint(&y, x2);
    y = add_dint(&y, &PC[1]); // degree 2
    y = mul_dint(&y, x2);
    add_dint(&y, &PC[0]) // degree 0
}

/// `tan_accurate` of CORE-MATH in the mode `R`, for a regular number `x` with
/// |x| > 0x1.d12ed0af1a27ep-27.
///
/// The integer arithmetic does not depend on the mode. The C's operations that
/// do are the two sums of the table of exceptions (a double plus a tiny one,
/// added under `fesetround`) and the conversion `dint_tod`; they are
/// `round_sum::<R>` and `dint_tod::<R>`. The test of the 54 upper bits is
/// the same in every mode (it is an integer test: if the interval of the 86
/// ulps lies in one cell between a double and a midpoint, the result is
/// the same for each mode that rounds that cell).
#[inline(never)]
pub(super) fn tan_accurate<R: Rounding>(x: f64) -> f64 {
    let absx = if x > 0.0 { x } else { -x };

    let mut xx = dint_fromd(absx);

    // Reduce the argument: |X - x/(2pi) mod 1| < 2^-126.67 X, 0 <= X < 1.
    reduce(&mut xx);

    let mut is_tan = true;
    let mut neg = x < 0.0;

    // Write X = i/2^11 + r with 0 <= r < 2^-11.
    let mut i = reduce2(&mut xx); // exact

    i &= 0x3ff; // if pi <= x < 2*pi, tan(x) = tan(x-pi)

    // Now i < 2^10.
    if (i & 0x200) != 0 {
        // pi/2 <= x < pi: tan(x) = -1/tan(x-pi/2)
        is_tan = false;
        neg = !neg;
        i &= 0x1ff;
    }

    // Now 0 <= i < 2^9.
    if (i & 0x100) != 0 {
        // pi/4 <= x < pi/2: tan(x) = 1/tan(pi/2-x)
        is_tan = !is_tan;
        xx.sgn = 1; // negate X
        xx = add_dint(&MAGIC, &xx); // X -> 2^-11 - X
        // Here 256 <= i <= 511.
        i = 0x1ff - i;
        // Now 0 <= i < 256.
    }

    // Now 0 <= i < 256 and 0 <= X < 2^-11. If is_tan, tan |x| = tan2pi(R (1 + eps)),
    // otherwise cot2pi(R (1 + eps)), with R = i/2^11 + X, 0 <= R < 1/4 and
    // |eps| < 2^-126.67.
    let x2 = mul_dint(&xx, &xx); // approximates X^2
    let u = eval_pc(&x2); // cos2pi(X), 0.999 < U <= 1
    let v = eval_ps(&xx, &x2); // sin2pi(X), 0 <= V < 0.0005

    // sin2pi(R) ~ sin2pi(i/2^11) cos2pi(X) + cos2pi(i/2^11) sin2pi(X).
    let uu = mul_dint(&S[i], &u);
    let vv = mul_dint(&C[i], &v);
    let sin = add_dint(&uu, &vv);
    // |sin|x| - S| < |S| 2^-122.650.

    // cos2pi(R) ~ cos2pi(i/2^11) cos2pi(X) - sin2pi(i/2^11) sin2pi(X).
    let u = mul_dint(&C[i], &u);
    let mut v = mul_dint(&S[i], &v);
    v.sgn = 1 - v.sgn; // negate V
    let cos = add_dint(&u, &v);
    // |cos|x| - C| < |C| 2^-123.367.

    // If is_tan, compute S/C, otherwise C/S.
    let mut u = if is_tan {
        div_dint(&sin, &cos)
    } else {
        div_dint(&cos, &sin)
    };
    // The total relative error is < 2^-121.578, less than 86 ulps.

    let err: u64 = 86;
    let lo0 = u.lo.wrapping_sub(err);
    let hi0 = u.hi.wrapping_sub(u64::from(lo0 > u.lo));
    let lo1 = u.lo.wrapping_add(err);
    let hi1 = u.hi.wrapping_add(u64::from(lo1 < u.lo));
    // Check that the upper 54 bits are equal.
    if (hi0 >> 10) != (hi1 >> 10) {
        let exceptions: [[f64; 3]; 2] = [
            // The following has 78 identical bits after the round bit.
            [
                b(0x3e9dffffffffff1f), // 0x1.dffffffffff1fp-22
                b(0x3e9e000000000151), // 0x1.e000000000151p-22
                b(0x3b3fffffffffffff), // 0x1.fffffffffffffp-76
            ],
            // The following has 72 identical bits after the round bit.
            [
                b(0x3eadfffffffffc7c), // 0x1.dfffffffffc7cp-21
                b(0x3eae000000000546), // 0x1.e000000000546p-21
                b(0xb6c658bcedb6e1d4), // -0x1.658bcedb6e1d4p-147
            ],
        ];
        for e in &exceptions {
            if x.abs() == e[0] {
                // The C adds the two doubles in the mode: e[1] is a double
                // and e[2] a tiny amount that decides the direction.
                return if x > 0.0 {
                    round_sum::<R>(e[1], e[2])
                } else {
                    round_sum::<R>(-e[1], -e[2])
                };
            }
        }
        // Otherwise this is a hard-to-round case, but all of them are known
        // and pass all tests.
    }

    if neg {
        u.sgn = 1 - u.sgn;
    }

    dint_tod::<R>(&u)
}

#[cfg(test)]
mod tests {
    use super::tan_accurate;
    use crate::rounding::Nearest;
    use crate::tan;

    /// The two arguments of the table of exceptions: the accurate path alone
    /// must round them (and their negatives) as `tan` does. The oracle comparison
    /// reaches the first only when `tan` sends it here, so this checks both.
    #[test]
    fn exceptions_are_rounded_correctly() {
        for bits in [0x3e9dffffffffff1fu64, 0x3eadfffffffffc7c] {
            for x in [f64::from_bits(bits), -f64::from_bits(bits)] {
                assert_eq!(
                    tan_accurate::<Nearest>(x).to_bits(),
                    tan(x).to_bits(),
                    "the accurate path of tan rounds {x:e} wrongly"
                );
            }
        }
    }
}
