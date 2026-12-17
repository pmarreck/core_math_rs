//! The inputs on which CORE-MATH's `cr_atan2` gave up until revision
//! b438e5e4, with their correctly rounded results: the reference the port's
//! answers on them are held to.
//!
//! This file is ours, not a translation of CORE-MATH code, and only the tests
//! use it. On 25 input pairs of CORE-MATH's own worst-case file `atan2.wc` (26
//! lines; one pair is listed twice) the accurate path computes atan2 to within
//! its error bound of a double or of a midpoint between two doubles, cannot
//! tell which side the exact value is on, and before b438e5e4 ended the
//! program ("Unexpected worst-case found"). They were reported to CORE-MATH in
//! December 2026 (docs/plan_context/atan2-upstream-report.md). Upstream now
//! answers them, and the pairs with the same significands and both exponents
//! shifted alike, with y/x (`exceptions` in tint.h, ported in tint.rs); the
//! test `the_exceptional_cases_give_mpfrs_result` requires that answer to be
//! the correctly rounded one on every pair, with `y` positive and negated.
//!
//! Every value is atan2 of the pair correctly rounded to binary64 by MPFR
//! (`mpfr_atan2` at 53 bits in each rounding mode, with the binary64 exponent
//! range), produced by `tests/mpfr/atan2.c`, the program `./test` builds and
//! compares this table with bit for bit: the test `the_table_matches_mpfr`
//! below, on every input in all four rounding modes. The tests of the
//! exceptional cases then hold `atan2_with` in each mode (the C's `y / x`
//! rounded in the mode, `quotient.rs`) to the same values.
//!
//! The pairs have a positive `y`. atan2(-y, x) is -atan2(y, x), and
//! [`correctly_rounded`] answers for the pairs with `y` negated too: the
//! result is negated, which exchanges the upward and downward modes.

use crate::RoundingMode;

/// One input pair (`y` and `x` as bits) and atan2(y, x) correctly rounded in
/// each mode, as bits.
struct Known {
    y: u64,
    x: u64,
    nearest: u64,
    upward: u64,
    downward: u64,
    toward_zero: u64,
}

/// The pairs, in the order of their first appearance in `atan2.wc`.
const KNOWN: [Known; 25] = [
    // atan2(0x1.8000000000003p-51, 0x1.0000000000003p+0)
    Known {
        y: 0x3cc8000000000003,
        x: 0x3ff0000000000003,
        nearest: 0x3cc7ffffffffffff,
        upward: 0x3cc7ffffffffffff,
        downward: 0x3cc7fffffffffffe,
        toward_zero: 0x3cc7fffffffffffe,
    },
    // atan2(0x1.7fffffffffffdp-51, 0x1.ffffffffffffap-1)
    Known {
        y: 0x3cc7fffffffffffd,
        x: 0x3feffffffffffffa,
        nearest: 0x3cc8000000000002,
        upward: 0x3cc8000000000002,
        downward: 0x3cc8000000000001,
        toward_zero: 0x3cc8000000000001,
    },
    // atan2(0x1.dffffffffffe2p-49, 0x1.3ffffffffffe2p-1)
    Known {
        y: 0x3cedffffffffffe2,
        x: 0x3fe3ffffffffffe2,
        nearest: 0x3cf800000000000c,
        upward: 0x3cf800000000000d,
        downward: 0x3cf800000000000c,
        toward_zero: 0x3cf800000000000c,
    },
    // atan2(0x1.4ffffffffffebp-48, 0x1.bffffffffffd6p-1)
    Known {
        y: 0x3cf4ffffffffffeb,
        x: 0x3febffffffffffd6,
        nearest: 0x3cf800000000000c,
        upward: 0x3cf800000000000d,
        downward: 0x3cf800000000000c,
        toward_zero: 0x3cf800000000000c,
    },
    // atan2(0x1.e00000000000fp-50, 0x1.400000000000fp-1)
    Known {
        y: 0x3cde00000000000f,
        x: 0x3fe400000000000f,
        nearest: 0x3ce7fffffffffffa,
        upward: 0x3ce7fffffffffffb,
        downward: 0x3ce7fffffffffffa,
        toward_zero: 0x3ce7fffffffffffa,
    },
    // atan2(0x1.dffffffffffb5p-47, 0x1.fffffffffff88p-1)
    Known {
        y: 0x3d0dffffffffffb5,
        x: 0x3fefffffffffff88,
        nearest: 0x3d0e000000000026,
        upward: 0x3d0e000000000026,
        downward: 0x3d0e000000000025,
        toward_zero: 0x3d0e000000000025,
    },
    // atan2(0x1.e00000000001ep-49, 0x1.400000000001ep-1)
    Known {
        y: 0x3cee00000000001e,
        x: 0x3fe400000000001e,
        nearest: 0x3cf7fffffffffff4,
        upward: 0x3cf7fffffffffff5,
        downward: 0x3cf7fffffffffff4,
        toward_zero: 0x3cf7fffffffffff4,
    },
    // atan2(0x1.b00000000001bp-49, 0x1.200000000001bp-1)
    Known {
        y: 0x3ceb00000000001b,
        x: 0x3fe200000000001b,
        nearest: 0x3cf7fffffffffff4,
        upward: 0x3cf7fffffffffff5,
        downward: 0x3cf7fffffffffff4,
        toward_zero: 0x3cf7fffffffffff4,
    },
    // atan2(0x1.800000000000cp-50, 0x1.000000000000cp-1)
    Known {
        y: 0x3cd800000000000c,
        x: 0x3fe000000000000c,
        nearest: 0x3ce7fffffffffffa,
        upward: 0x3ce7fffffffffffb,
        downward: 0x3ce7fffffffffffa,
        toward_zero: 0x3ce7fffffffffffa,
    },
    // atan2(0x1.2000000000012p-48, 0x1.8000000000024p-1)
    Known {
        y: 0x3cf2000000000012,
        x: 0x3fe8000000000024,
        nearest: 0x3cf7fffffffffff4,
        upward: 0x3cf7fffffffffff5,
        downward: 0x3cf7fffffffffff4,
        toward_zero: 0x3cf7fffffffffff4,
    },
    // atan2(0x1.8000000000006p-51, 0x1.0000000000006p-1)
    Known {
        y: 0x3cc8000000000006,
        x: 0x3fe0000000000006,
        nearest: 0x3cd7fffffffffffd,
        upward: 0x3cd7fffffffffffe,
        downward: 0x3cd7fffffffffffd,
        toward_zero: 0x3cd7fffffffffffd,
    },
    // atan2(0x1.7fffffffffff4p-49, 0x1.fffffffffffe8p-1)
    Known {
        y: 0x3ce7fffffffffff4,
        x: 0x3fefffffffffffe8,
        nearest: 0x3ce8000000000006,
        upward: 0x3ce8000000000007,
        downward: 0x3ce8000000000006,
        toward_zero: 0x3ce8000000000006,
    },
    // atan2(0x1.2000000000009p-49, 0x1.8000000000012p-1)
    Known {
        y: 0x3ce2000000000009,
        x: 0x3fe8000000000012,
        nearest: 0x3ce7fffffffffffa,
        upward: 0x3ce7fffffffffffb,
        downward: 0x3ce7fffffffffffa,
        toward_zero: 0x3ce7fffffffffffa,
    },
    // atan2(0x1.1fffffffffff7p-49, 0x1.7ffffffffffeep-1)
    Known {
        y: 0x3ce1fffffffffff7,
        x: 0x3fe7ffffffffffee,
        nearest: 0x3ce8000000000006,
        upward: 0x3ce8000000000007,
        downward: 0x3ce8000000000006,
        toward_zero: 0x3ce8000000000006,
    },
    // atan2(0x1.affffffffffe5p-49, 0x1.1ffffffffffe5p-1)
    Known {
        y: 0x3ceaffffffffffe5,
        x: 0x3fe1ffffffffffe5,
        nearest: 0x3cf800000000000c,
        upward: 0x3cf800000000000d,
        downward: 0x3cf800000000000c,
        toward_zero: 0x3cf800000000000c,
    },
    // atan2(0x1.7fffffffffffap-50, 0x1.ffffffffffff4p-1)
    Known {
        y: 0x3cd7fffffffffffa,
        x: 0x3feffffffffffff4,
        nearest: 0x3cd8000000000003,
        upward: 0x3cd8000000000004,
        downward: 0x3cd8000000000003,
        toward_zero: 0x3cd8000000000003,
    },
    // atan2(0x1.1ffffffffffeep-48, 0x1.7ffffffffffdcp-1)
    Known {
        y: 0x3cf1ffffffffffee,
        x: 0x3fe7ffffffffffdc,
        nearest: 0x3cf800000000000c,
        upward: 0x3cf800000000000d,
        downward: 0x3cf800000000000c,
        toward_zero: 0x3cf800000000000c,
    },
    // atan2(0x1.7ffffffffffe8p-48, 0x1.fffffffffffdp-1)
    Known {
        y: 0x3cf7ffffffffffe8,
        x: 0x3fefffffffffffd0,
        nearest: 0x3cf800000000000c,
        upward: 0x3cf800000000000d,
        downward: 0x3cf800000000000c,
        toward_zero: 0x3cf800000000000c,
    },
    // atan2(0x1.1ffffffffffe5p-47, 0x1.fffffffffffb8p-1)
    Known {
        y: 0x3d01ffffffffffe5,
        x: 0x3fefffffffffffb8,
        nearest: 0x3d0200000000000e,
        upward: 0x3d0200000000000e,
        downward: 0x3d0200000000000d,
        toward_zero: 0x3d0200000000000d,
    },
    // atan2(0x1.dfffffffffff1p-50, 0x1.3fffffffffff1p-1)
    Known {
        y: 0x3cddfffffffffff1,
        x: 0x3fe3fffffffffff1,
        nearest: 0x3ce8000000000006,
        upward: 0x3ce8000000000007,
        downward: 0x3ce8000000000006,
        toward_zero: 0x3ce8000000000006,
    },
    // atan2(0x1.5000000000015p-48, 0x1.c00000000002ap-1)
    Known {
        y: 0x3cf5000000000015,
        x: 0x3fec00000000002a,
        nearest: 0x3cf7fffffffffff4,
        upward: 0x3cf7fffffffffff5,
        downward: 0x3cf7fffffffffff4,
        toward_zero: 0x3cf7fffffffffff4,
    },
    // atan2(0x1.200000000001bp-48, 0x1.0000000000024p-1)
    Known {
        y: 0x3cf200000000001b,
        x: 0x3fe0000000000024,
        nearest: 0x3d01fffffffffff3,
        upward: 0x3d01fffffffffff3,
        downward: 0x3d01fffffffffff2,
        toward_zero: 0x3d01fffffffffff2,
    },
    // atan2(0x1.8000000000003p-52, 0x1.0000000000003p-1)
    Known {
        y: 0x3cb8000000000003,
        x: 0x3fe0000000000003,
        nearest: 0x3cc7ffffffffffff,
        upward: 0x3cc7ffffffffffff,
        downward: 0x3cc7fffffffffffe,
        toward_zero: 0x3cc7fffffffffffe,
    },
    // atan2(0x1.8000000000018p-49, 0x1.0000000000018p-1)
    Known {
        y: 0x3ce8000000000018,
        x: 0x3fe0000000000018,
        nearest: 0x3cf7fffffffffff4,
        upward: 0x3cf7fffffffffff5,
        downward: 0x3cf7fffffffffff4,
        toward_zero: 0x3cf7fffffffffff4,
    },
    // atan2(0x1.e00000000004bp-48, 0x1.000000000003cp-1)
    Known {
        y: 0x3cfe00000000004b,
        x: 0x3fe000000000003c,
        nearest: 0x3d0dffffffffffdb,
        upward: 0x3d0dffffffffffdb,
        downward: 0x3d0dffffffffffda,
        toward_zero: 0x3d0dffffffffffda,
    },
];

/// atan2(y, x) correctly rounded in `mode`, when the pair is one of those on
/// which CORE-MATH's accurate path gives up (or the pair with `y` negated);
/// otherwise `None`.
pub(super) fn correctly_rounded(y: f64, x: f64, mode: RoundingMode) -> Option<f64> {
    let negative = y.is_sign_negative();
    let known = KNOWN
        .iter()
        .find(|k| k.y == y.abs().to_bits() && k.x == x.to_bits())?;
    // atan2(-y, x) = -atan2(y, x): negating exchanges upward and downward.
    let mode = match (mode, negative) {
        (RoundingMode::Upward, true) => RoundingMode::Downward,
        (RoundingMode::Downward, true) => RoundingMode::Upward,
        (mode, _) => mode,
    };
    let bits = match mode {
        RoundingMode::Nearest => known.nearest,
        RoundingMode::Upward => known.upward,
        RoundingMode::Downward => known.downward,
        RoundingMode::TowardZero => known.toward_zero,
    };
    let result = f64::from_bits(bits);
    Some(if negative { -result } else { result })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{KNOWN, correctly_rounded};
    use crate::RoundingMode::{self, Downward, Nearest, TowardZero, Upward};
    use crate::atan2::atan2;
    use crate::atan2::modes::atan2_result;
    use crate::atan2::refine::atan2_accurate;
    use crate::rounding::{Downward as D, Nearest as N, Rounding, TowardZero as Z, Upward as U};
    use std::io::Write;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    const SIGN: u64 = 1 << 63;
    /// The modes in the order of the MPFR program's columns.
    pub(crate) const MODES: [RoundingMode; 4] = [Nearest, Upward, Downward, TowardZero];

    /// `atan2` in the mode: the result, or the closest result as the error
    /// where the C gives up (`atan2_result::<R>`, the mode as a value).
    pub(crate) fn in_mode(mode: RoundingMode, y: f64, x: f64) -> Result<f64, f64> {
        match mode {
            Nearest => atan2_result::<N>(y, x),
            Upward => atan2_result::<U>(y, x),
            Downward => atan2_result::<D>(y, x),
            TowardZero => atan2_result::<Z>(y, x),
        }
    }

    /// `atan2_accurate` in the mode, as the exceptional cases reach it.
    fn accurate_in(mode: RoundingMode, y: f64, x: f64) -> Result<f64, f64> {
        fn run<R: Rounding>(y: f64, x: f64) -> Result<f64, f64> {
            atan2_accurate::<R>(y, x)
        }
        match mode {
            Nearest => run::<N>(y, x),
            Upward => run::<U>(y, x),
            Downward => run::<D>(y, x),
            TowardZero => run::<Z>(y, x),
        }
    }

    pub(crate) fn environment(name: &str) -> PathBuf {
        match std::env::var_os(name) {
            Some(value) => PathBuf::from(value),
            None => panic!("{name} is not set: run these tests through tests/core-math/check.sh"),
        }
    }

    /// Every pair of the table, then every pair with `y` negated.
    fn pairs() -> Vec<(u64, u64)> {
        let positive = KNOWN.iter().map(|k| (k.y, k.x));
        positive
            .clone()
            .chain(positive.map(|(y, x)| (y | SIGN, x)))
            .collect()
    }

    /// The MPFR program's results for each pair: nearest, upward, downward
    /// and toward zero, as bits.
    pub(crate) fn mpfr(pairs: &[(u64, u64)]) -> Vec<[u64; 4]> {
        let mut child = Command::new(environment("CORE_MATH_MPFR_ATAN2"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        // The input goes from a thread of its own, so that a long input does not
        // wait on an output pipe nobody reads yet.
        let mut input = child.stdin.take().unwrap();
        let text: String = pairs
            .iter()
            .map(|(y, x)| format!("{y:016x} {x:016x}\n"))
            .collect();
        let writer = std::thread::spawn(move || input.write_all(text.as_bytes()));
        let output = child.wait_with_output().unwrap();
        writer.join().unwrap().unwrap();
        assert!(output.status.success(), "the MPFR program failed");
        let text = String::from_utf8(output.stdout).unwrap();
        let rows: Vec<[u64; 4]> = text
            .lines()
            .map(|line| {
                let words: Vec<u64> = line
                    .split_whitespace()
                    .map(|word| u64::from_str_radix(word, 16).unwrap())
                    .collect();
                assert_eq!(
                    words.len(),
                    10,
                    "an MPFR line has the pair and four results with their flags"
                );
                // the flags (decimal) are in between
                [words[2], words[4], words[6], words[8]]
            })
            .collect();
        assert_eq!(
            rows.len(),
            pairs.len(),
            "the MPFR program answered a different count"
        );
        rows
    }

    #[test]
    fn the_table_has_25_distinct_pairs_with_positive_y() {
        assert_eq!(KNOWN.len(), 25);
        let mut pairs: Vec<(u64, u64)> = KNOWN.iter().map(|k| (k.y, k.x)).collect();
        assert!(pairs.iter().all(|&(y, _)| y & SIGN == 0));
        pairs.sort_unstable();
        pairs.dedup();
        assert_eq!(pairs.len(), 25, "a pair is listed twice");
    }

    /// The table against MPFR, bit for bit: every pair, with `y` positive and
    /// negated, in all four rounding modes.
    #[test]
    #[ignore = "needs the MPFR program (CORE_MATH_MPFR_ATAN2): tests/core-math/check.sh runs it by name"]
    fn the_table_matches_mpfr() {
        let pairs = pairs();
        let reference = mpfr(&pairs);
        let mut mismatches = Vec::new();
        for (&(y, x), results) in pairs.iter().zip(&reference) {
            for (mode, &want) in MODES.iter().zip(results) {
                let got = correctly_rounded(f64::from_bits(y), f64::from_bits(x), *mode)
                    .map(f64::to_bits);
                if got != Some(want) {
                    mismatches.push(format!(
                        "atan2({y:#018x}, {x:#018x}) {mode:?}: table {got:x?}, MPFR {want:#018x}"
                    ));
                }
            }
        }
        println!(
            "mpfr-compare atan2 inputs={} negated_inputs={} modes={} results={} mismatches={}",
            KNOWN.len(),
            KNOWN.len(),
            MODES.len(),
            pairs.len() * MODES.len(),
            mismatches.len()
        );
        assert_eq!(
            mismatches,
            Vec::<String>::new(),
            "results of the table differ from MPFR's"
        );
    }

    /// The C's exceptional cases (`exceptions` in tint.h, ported in tint.rs)
    /// answer every pair, with `y` positive and negated, in each of the four
    /// rounding modes, through the accurate path, the function of the mode and
    /// (to nearest) the public function alike, and the answer is the table's:
    /// MPFR's correctly rounded result in the mode (`y / x` in the mode, the
    /// directed ones included: `quotient.rs`).
    #[test]
    fn the_exceptional_cases_give_mpfrs_result() {
        let pairs = pairs();
        for &(y, x) in &pairs {
            let (yf, xf) = (f64::from_bits(y), f64::from_bits(x));
            for mode in MODES {
                let want = correctly_rounded(yf, xf, mode).map(f64::to_bits);
                let accurate = accurate_in(mode, yf, xf).map(f64::to_bits).ok();
                let result = in_mode(mode, yf, xf).map(f64::to_bits).ok();
                assert!(
                    accurate == want && result == want,
                    "atan2({y:#018x}, {x:#018x}) {mode:?}: accurate path {accurate:x?}, atan2 {result:x?}, MPFR {want:x?}"
                );
            }
            let public = Some(atan2(yf, xf).to_bits());
            let want = correctly_rounded(yf, xf, Nearest).map(f64::to_bits);
            assert_eq!(
                public, want,
                "atan2({y:#018x}, {x:#018x}), the public function"
            );
        }
        println!(
            "atan2 exceptions: {} pairs give MPFR's correctly rounded result in 4 modes",
            pairs.len()
        );
    }

    /// The inputs of upstream's exceptional cases as the C matches them: each
    /// entry of `T` with the four sign combinations, scaled by 2^k for every
    /// seventh k that keeps both operands normal (and the largest), and scaled
    /// until y is subnormal wherever it stays exact (the flag is true there).
    pub(crate) fn family_inputs() -> Vec<(u64, u64, bool)> {
        use crate::atan2::tint::T;
        let mut inputs: Vec<(u64, u64, bool)> = Vec::new();
        for entry in &T {
            let (yb, xb) = (entry[0].to_bits(), entry[1].to_bits());
            let (ey, ex) = ((yb >> 52) as i64, (xb >> 52) as i64);
            let (low, high) = (1 - ey.min(ex), 2046 - ey.max(ex));
            let m = (yb & 0x000f_ffff_ffff_ffff) | 1 << 52;
            for sign in 0..4u64 {
                let (sy, sx) = ((sign & 1) << 63, (sign >> 1) << 63);
                let mut ks: Vec<i64> = (low..=high).step_by(7).collect();
                ks.push(high);
                for k in ks {
                    let shift = (k as u64) << 52;
                    inputs.push((
                        sy | yb.wrapping_add(shift),
                        sx | xb.wrapping_add(shift),
                        false,
                    ));
                }
                // y subnormal (its field 0 when ey + k <= 0) and exact: y is
                // m 2^(ey + k - 1) units of 2^-1074
                for k in (1 - ey - 60)..(1 - ey) {
                    let drop = (1 - ey - k) as u32;
                    if ex + k < 1 || drop >= 53 || m & ((1 << drop) - 1) != 0 {
                        continue;
                    }
                    let shift = (k as u64) << 52;
                    inputs.push((sy | (m >> drop), sx | xb.wrapping_add(shift), true));
                }
            }
        }
        inputs
    }

    /// Upstream's exceptional cases (`T` in tint.rs, from tint.h) as the C
    /// matches them: each entry with the four sign combinations, scaled by 2^k
    /// for every seventh k that keeps both operands normal (and the largest),
    /// and scaled until y is subnormal wherever it stays exact. The port's
    /// atan2 in each mode must be MPFR's correctly rounded result on each. It
    /// gives up only where the C does: on the inputs with a subnormal y on
    /// which upstream's match fails (it compares encodings; the C gives up on
    /// 32 of them to nearest and on 164 in each directed mode, which the
    /// test requires), where its closest result must be MPFR's, or in a
    /// directed mode may be the double next to it: the conversion that gave up
    /// cannot tell which side of a double the exact value is on, and where it
    /// guesses the other side the directed result is one double off (4 inputs
    /// of the 164, with `y` of either sign, downward and toward zero; the C run
    /// to completion gives the same).
    #[test]
    #[ignore = "needs the MPFR program (CORE_MATH_MPFR_ATAN2): tests/core-math/check.sh runs it by name"]
    fn upstreams_exceptional_families_give_mpfrs_result() {
        let inputs = family_inputs();
        let pairs: Vec<(u64, u64)> = inputs.iter().map(|&(y, x, _)| (y, x)).collect();
        let reference = mpfr(&pairs);
        let subnormal = inputs.iter().filter(|input| input.2).count();
        let (mut wrong, mut gave_up, mut adjacent) = (Vec::new(), [0usize; 4], [0usize; 4]);
        for (&(y, x, subnormal), results) in inputs.iter().zip(&reference) {
            for (n, mode) in MODES.into_iter().enumerate() {
                let want = results[n];
                match in_mode(mode, f64::from_bits(y), f64::from_bits(x)) {
                    Ok(r) if r.to_bits() == want => {}
                    Err(e) if subnormal && e.to_bits() == want => gave_up[n] += 1,
                    // the double next to MPFR's, in a directed mode only
                    Err(e) if subnormal && n > 0 && e.to_bits().abs_diff(want) == 1 => {
                        gave_up[n] += 1;
                        adjacent[n] += 1;
                    }
                    other => wrong.push(format!(
                        "atan2({y:#018x}, {x:#018x}) {mode:?}: {other:x?}, MPFR {want:#018x}"
                    )),
                }
            }
        }
        println!(
            "atan2 exception families: inputs={} subnormal_y={subnormal} gave_up={},{},{},{} next_to_mpfr={},{},{},{} wrong={}",
            inputs.len(),
            gave_up[0],
            gave_up[1],
            gave_up[2],
            gave_up[3],
            adjacent[0],
            adjacent[1],
            adjacent[2],
            adjacent[3],
            wrong.len()
        );
        assert_eq!(wrong, Vec::<String>::new(), "results that are not MPFR's");
        assert_eq!(
            gave_up,
            [32, 164, 164, 164],
            "the give-ups (subnormal y) are not the known ones"
        );
    }
}
