// Correctly-rounded natural logarithm of the gamma function for binary64 value.
//
// Copyright (c) 2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated this file into Rust from src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: the assignments to `signgam` in `cr_lgamma` (lines 876, 898, 905, 913, 1018 and 1020).

//! The sign of the gamma function that CORE-MATH's `cr_lgamma` stores in the
//! global `signgam`. The public pair carries it without mutable state.

use super::tables::UBRD;

/// The value `cr_lgamma(x)` stores in `signgam`.
///
/// It is 1 for a NaN, an infinity, the huge arguments and every `x` above zero
/// that is an integer or not below -0.5 (where the gamma function is positive),
/// and `1 - 2 * s` with `s` the sign bit of `x` for a zero, a negative integer
/// and a magnitude below 0.5 (so -1 for `-0`, as the C has it). For a negative
/// `x` of magnitude 0.5 or more that is not an integer it is the sign of
/// gamma(x): -1 when the integer part below `x` is odd.
pub(super) fn lgamma_sign(x: f64) -> i32 {
    let t = x.to_bits();
    let nx = t << 1;
    let negative = i32::from(t >> 63 != 0);
    if nx >= 0xfeaea9b24f16a34c {
        // |x| >= 2^1014.5, infinities and NaNs
        return 1;
    }
    let fx = x.floor();
    if fx == x {
        // x is an integer
        if x <= 0.0 {
            return 1 - 2 * negative;
        }
        return 1;
    }
    if ((nx >> 38) as u32) < UBRD[0] {
        // |x| < 0.5
        return 1 - 2 * negative;
    }
    if negative != 0 {
        return 1 - 2 * ((fx as i64) & 1) as i32;
    }
    1
}

#[cfg(test)]
mod tests {
    use crate::{
        Downward, Nearest, Rounding, TowardZero, Upward, lgamma_r, lgamma_r_status, lgamma_r_with,
        lgamma_status,
    };
    use std::ffi::OsStr;
    use std::io::Write;
    use std::process::{Command, Stdio};

    /// The inputs: the special values, the integers and half-integers from -300
    /// to 300 with their neighbors, and pseudo-random arguments of every exponent.
    fn inputs() -> Vec<u64> {
        let mut bits = vec![
            0,
            1 << 63,
            0x7ff0_0000_0000_0000,
            0xfff0_0000_0000_0000,
            0x7ff8_0000_0000_0000,
            0xfff0_0000_0000_0001,
            0xfff8_0000_0000_1234,
            0xff57_54d9_278b_51a5,
            0x7f57_54d9_278b_51a6,
            0x7f57_54d9_278b_51a7,
            0x7f57_54d9_278b_51a8,
            0xff57_54d9_278b_51a6,
            0x7fef_ffff_ffff_ffff,
            0xffef_ffff_ffff_ffff,
        ];
        for k in -600..=600i32 {
            let center = (f64::from(k) / 2.0).to_bits();
            for delta in 0..=3u64 {
                bits.push(center.wrapping_add(delta));
                bits.push(center.wrapping_sub(delta));
            }
        }
        let mut state = 0x6c67_616d_6d61_0001_u64;
        for _ in 0..300_000 {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            bits.push(z ^ (z >> 31));
        }
        bits
    }

    /// The sign the C stores in `signgam` on every input of the oracle's
    /// comparison, from `oracle evalsign` (set by the check; without it the
    /// test has nothing to compare with and says so).
    #[test]
    fn sign_is_the_signgam_of_the_c() {
        let Some(oracle) = std::env::var_os("CORE_MATH_ORACLE") else {
            println!("lgamma-sign skipped: CORE_MATH_ORACLE is not set");
            return;
        };
        let mut inputs = inputs();
        inputs.sort_unstable();
        inputs.dedup();
        check::<Nearest>(&oracle, "nearest", &inputs);
        check::<Upward>(&oracle, "upward", &inputs);
        check::<Downward>(&oracle, "downward", &inputs);
        check::<TowardZero>(&oracle, "towardzero", &inputs);
        println!("lgamma-sign distinct_inputs={} mismatches=0", inputs.len());
    }

    fn check<R: Rounding>(oracle: &OsStr, mode: &str, inputs: &[u64]) {
        let out = std::env::temp_dir().join(format!("lgamma-sign-{}-{mode}", std::process::id()));
        let mut child = Command::new(oracle)
            .args(["evalsign", mode, "lgamma"])
            .arg(&out)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the oracle starts");
        let bytes: Vec<u8> = inputs.iter().flat_map(|b| b.to_ne_bytes()).collect();
        child.stdin.take().unwrap().write_all(&bytes).unwrap();
        assert!(child.wait().unwrap().success(), "oracle evalsign failed");
        let answers = std::fs::read(&out).unwrap();
        std::fs::remove_file(&out).unwrap();
        assert_eq!(answers.len(), 8 * inputs.len());
        for (input, answer) in inputs.iter().zip(answers.chunks(8)) {
            let c = i64::from_ne_bytes(answer.try_into().unwrap());
            let x = f64::from_bits(*input);
            let (value, status) = lgamma_status::<R>(x);
            let bits = |(v, sign): (f64, i32)| (v.to_bits(), i64::from(sign));
            let expected = (value.to_bits(), c);
            assert_eq!(
                bits(lgamma_r_with::<R>(x)),
                expected,
                "{mode} {input:#018x}"
            );
            let (pair, flags) = lgamma_r_status::<R>(x);
            assert_eq!(bits(pair), expected, "{mode} {input:#018x}");
            assert_eq!(flags, status, "{mode} {input:#018x}");
            if mode == "nearest" {
                assert_eq!(bits(lgamma_r(x)), expected, "{input:#018x}");
            }
        }
    }
}
