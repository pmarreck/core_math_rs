//! The inputs on which CORE-MATH's `cr_atan2` gives up, with their correctly
//! rounded results.
//!
//! This file is ours, not a translation of CORE-MATH code. On 25 input pairs
//! of CORE-MATH's own worst-case file `atan2.wc` (26 lines; one pair is listed
//! twice) the accurate path computes atan2 to within its error bound of a
//! double or of a midpoint between two doubles, cannot tell which side the
//! exact value is on, and ends the program ("Unexpected worst-case found").
//! They were reported to CORE-MATH in December 2026
//! (docs/plan_context/atan2-upstream-report.md). The port consults this table
//! where the C gives up, so that it returns the correctly rounded result on
//! these inputs and `RoundingUnproven` remains for inputs nobody has found.
//!
//! Every value is atan2 of the pair correctly rounded to binary64 by MPFR
//! (`mpfr_atan2` at 53 bits in each rounding mode, with the binary64 exponent
//! range), produced by `tests/mpfr/atan2.c`, the program `./test` builds and
//! compares this table with bit for bit: the test
//! `the_table_matches_mpfr` below, on every input in all four rounding modes.
//! Nothing here comes from CORE-MATH's arithmetic. Of the 25 nearest results,
//! 23 equal the approximation the C reaches when its give-up is skipped
//! (`tint_tod`'s conversion); the two inputs just below a midpoint (the
//! first and the 23rd) round to the double above it, which that conversion
//! misses.
//!
//! The pairs have a positive `y`. atan2(-y, x) is -atan2(y, x), so the C gives
//! up on the pairs with `y` negated too, and [`correctly_rounded`] answers for
//! them: the result is negated, which exchanges the upward and downward modes.
//! Only the results for these exact pairs are known; atan2 of other negative
//! `x` or of other inputs the C may give up on stays unproven.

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
mod tests {
    use super::{KNOWN, correctly_rounded};
    use crate::RoundingMode::{self, Downward, Nearest, TowardZero, Upward};
    use crate::atan2::refine::atan2_accurate;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    const SIGN: u64 = 1 << 63;
    /// The modes in the order of the MPFR program's columns.
    const MODES: [RoundingMode; 4] = [Nearest, Upward, Downward, TowardZero];

    fn environment(name: &str) -> PathBuf {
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
    fn mpfr(pairs: &[(u64, u64)]) -> Vec<[u64; 4]> {
        let mut child = Command::new(environment("CORE_MATH_MPFR_ATAN2"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        for (y, x) in pairs {
            writeln!(input, "{y:016x} {x:016x}").unwrap();
        }
        drop(input);
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "the MPFR program failed");
        let text = String::from_utf8(output.stdout).unwrap();
        let rows: Vec<[u64; 4]> = text
            .lines()
            .map(|line| {
                let words: Vec<u64> = line
                    .split_whitespace()
                    .map(|word| u64::from_str_radix(word, 16).unwrap())
                    .collect();
                assert_eq!(words.len(), 6, "an MPFR line has the pair and four results");
                [words[2], words[3], words[4], words[5]]
            })
            .collect();
        assert_eq!(
            rows.len(),
            pairs.len(),
            "the MPFR program answered a different count"
        );
        rows
    }

    /// The results of CORE-MATH's C when its give-up returns (the continuing
    /// oracle of tests/core-math/check.sh): the closest result of its
    /// conversion, as bits.
    fn continuing(pairs: &[(u64, u64)]) -> Vec<u64> {
        let directory =
            std::env::temp_dir().join(format!("core-math-rs-known-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let (input, results) = (directory.join("inputs"), directory.join("results"));
        let bytes: Vec<u8> = pairs
            .iter()
            .flat_map(|&(y, x)| [y.to_ne_bytes(), x.to_ne_bytes()].concat())
            .collect();
        fs::write(&input, bytes).unwrap();
        let status = Command::new(environment("CORE_MATH_CONTINUE_ORACLE"))
            .args(["eval", "atan2"])
            .arg(&results)
            .stdin(fs::File::open(&input).unwrap())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "the continuing oracle failed");
        let answers = fs::read(&results).unwrap();
        fs::remove_dir_all(&directory).unwrap();
        let (words, rest) = answers.as_chunks::<8>();
        assert!(rest.is_empty());
        words.iter().map(|word| u64::from_ne_bytes(*word)).collect()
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

    /// The give-up of the accurate path, reached directly (the public
    /// functions never come here for these pairs, the table answers first):
    /// it must report the pair, and the closest result must be the one the
    /// C's conversion reaches when it goes on.
    #[test]
    fn the_give_up_returns_the_continuing_approximation() {
        let pairs = pairs();
        let approximations = continuing(&pairs);
        for (&(y, x), &approximation) in pairs.iter().zip(&approximations) {
            let got = atan2_accurate(f64::from_bits(y), f64::from_bits(x))
                .map(f64::to_bits)
                .map_err(f64::to_bits);
            assert_eq!(
                got,
                Err(approximation),
                "atan2({y:#018x}, {x:#018x}): the give-up"
            );
        }
        println!(
            "atan2 give-up: {} pairs report the continuing C's approximation",
            pairs.len()
        );
    }
}
