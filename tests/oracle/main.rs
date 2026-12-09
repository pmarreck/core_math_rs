//! The ports against CORE-MATH's own C, bit for bit.
//!
//! The check that runs this builds the C of src/binary64/NAME of the pinned
//! CORE-MATH (tests/oracle/oracle.c is the only code of ours in it) and sets
//! `CORE_MATH_ORACLE` to the program and `CORE_MATH_WORST_CASES` to the
//! directory holding NAME/NAME.wc. For each function the inputs are
//!
//! - every value of NAME.wc, CORE-MATH's own worst cases, read by the oracle
//!   the way support/check_worst_uni.c reads them;
//! - the special values: zeros, infinities, NaNs, subnormals, the extremes,
//!   the neighbors of every exponent boundary, the integers and their
//!   reciprocals, and each place where the C changes branch or where the
//!   results change character (domain limits, overflow, underflow), which
//!   `cases.rs` lists for each function;
//! - three kinds of random inputs from a fixed seed: uniform bit patterns,
//!   random mantissas with exponents spread uniformly over the range that
//!   matters to the function, and uniform values of an interval around
//!   where the function is not trivial.
//!
//! A NaN result is equal to any NaN; every other result, signed zero
//! included, must have the same bits as the C's. A mismatch fails the test
//! after listing the first of them.
//!
//! Where the C gives up on an input (atan2 does, on 25 pairs of its own
//! worst-case file), the port must not: its result must equal MPFR's, the
//! correctly rounded atan2 in round-to-nearest (`tests/mpfr/atan2.c`, run
//! through `CORE_MATH_MPFR_ATAN2`). MPFR is an independent reference that
//! rounds any input, so it holds the port to the correct result on every
//! input the C gives up on, including any a random input finds that the
//! port's table does not know.
//!
//! A function with the rounding mode as a type (`exp_with`) is also compared,
//! in each of the four modes, with the C run after `fesetround` of that mode
//! (`oracle evalm`), on the same inputs. Those runs print
//! `oracle-compare-rounding` lines, one per function and mode.
//!
//! `exp_status` (the result and the five exception flags, in each of the four
//! modes) is compared with the same C's flags (`oracle evalf`: the flags
//! cleared before each call and read after it) on the same inputs, and both
//! are held to the table of flags IEEE 754 requires (`status.rs`). Those runs
//! print `oracle-compare-status` lines.
//!
//! The harness is split by purpose: `inputs` (what is compared), `run` (the
//! oracle program and small helpers), `giveup` (the inputs the C gives up
//! on), `compare` (the bit-for-bit comparison) and `status` (the flags).

mod cases;
mod compare;
mod extras;
mod giveup;
mod inputs;
mod run;
mod status;

use cases::CASES;
use compare::{compare, compare_in};
use core_math_rs::RoundingUnproven;
pub use inputs::{MANTISSA, Rng, SIGN, around};
use run::{BAILED, environment, run_oracle, same, write_words};
use std::fs;

/// The port under test.
#[derive(Clone, Copy)]
pub enum Port {
    One(fn(f64) -> f64),
    Two(fn(f64, f64) -> f64),
    /// A function of two arguments whose C can give up on an input: the
    /// fallible form, which must fail exactly where the C gives up, and the
    /// total form, which must return the same result or approximation.
    TryTwo(
        fn(f64, f64) -> Result<f64, RoundingUnproven>,
        fn(f64, f64) -> f64,
    ),
}

impl Port {
    /// The number of arguments: each input is this many bit patterns.
    fn arity(&self) -> usize {
        match self {
            Port::One(_) => 1,
            Port::Two(_) | Port::TryTwo(..) => 2,
        }
    }
}

/// One function under test and what is particular to it.
#[derive(Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    pub port: Port,
    /// Bits where the C changes branch or the result its character.
    pub thresholds: &'static [u64],
    /// The inputs are positive only.
    pub positive: bool,
    /// Biased exponents the second kind of random inputs spreads over.
    pub exponents: (u64, u64),
    /// The interval the third kind of random inputs fills.
    pub interval: (f64, f64),
    /// More special inputs, particular to the function.
    pub extra: fn(&mut Vec<u64>),
}

/// The oracle's C may print on standard output and error with every function
/// of the C library, fortified or not, and exit; none of it may reach the
/// results. `chatty.c` (built into a second oracle by the check, with the
/// flags of the others) does all of that on every call, and gives up on 13.
#[test]
fn chatty_c_does_not_disturb_the_results() {
    let oracle = environment("CORE_MATH_CHATTY_ORACLE");
    let work = std::env::temp_dir().join(format!("core-math-rs-chatty-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut rng = Rng(0x4348_4154_5459);
    let mut inputs: Vec<u64> = (0..100_000).map(|_| rng.next_u64()).collect();
    inputs.push(13.0f64.to_bits());
    let input_file = work.join("inputs");
    write_words(&input_file, &inputs);
    let results = work.join("results");
    let got = run_oracle(&oracle, &["eval", "chatty"], &input_file, &results);
    fs::remove_dir_all(&work).unwrap();
    assert_eq!(got.len(), inputs.len());
    for (&input, &answer) in inputs.iter().zip(&got) {
        let expected = if f64::from_bits(input) == 13.0 {
            BAILED
        } else {
            (f64::from_bits(input) * 2.0).to_bits()
        };
        // BAILED is a NaN, but only BAILED matches it.
        let matches = if expected == BAILED || answer == BAILED {
            answer == expected
        } else {
            same(answer, expected)
        };
        assert!(
            matches,
            "the chatty C changed the result for {input:#018x}: {answer:#018x}, not {expected:#018x}"
        );
    }
}

macro_rules! oracle_tests {
    ($($name:ident),* $(,)?) => {$(
        #[test]
        fn $name() {
            let name = stringify!($name).strip_suffix("_matches_core_math").unwrap();
            compare(CASES.iter().find(|case| case.name == name).unwrap());
        }
    )*};
}

oracle_tests!(
    pow_matches_core_math,
    tan_matches_core_math,
    cos_matches_core_math,
    sin_matches_core_math,
    erfc_matches_core_math,
    erf_matches_core_math,
    log10_matches_core_math,
    log_matches_core_math,
    acosh_matches_core_math,
    asinh_matches_core_math,
    atanh_matches_core_math,
    tanh_matches_core_math,
    cosh_matches_core_math,
    sinh_matches_core_math,
    atan_matches_core_math,
    log2_matches_core_math,
    exp_matches_core_math,
    acos_matches_core_math,
    asin_matches_core_math,
    atan2_matches_core_math,
);

/// `exp_with` in each rounding mode against the C of `exp` run in that mode.
macro_rules! rounding_tests {
    ($($test:ident: $mode:literal, $marker:ident;)*) => {$(
        #[test]
        fn $test() {
            let case = CASES.iter().find(|case| case.name == "exp").unwrap();
            let port = Case { port: Port::One(core_math_rs::exp_with::<core_math_rs::$marker>), ..*case };
            compare_in(&port, Some($mode));
        }
    )*};
}

/// `exp_status` in each rounding mode against the result and the flags of
/// the C of `exp` run in that mode (`oracle evalf`).
macro_rules! status_tests {
    ($($test:ident: $mode:literal, $marker:ident;)*) => {$(
        #[test]
        fn $test() {
            status::compare_status($mode, core_math_rs::exp_status::<core_math_rs::$marker>);
        }
    )*};
}

status_tests!(
    exp_nearest_status_matches_core_math: "nearest", Nearest;
    exp_upward_status_matches_core_math: "upward", Upward;
    exp_downward_status_matches_core_math: "downward", Downward;
    exp_toward_zero_status_matches_core_math: "towardzero", TowardZero;
);

rounding_tests!(
    exp_nearest_matches_core_math_in_its_rounding_mode: "nearest", Nearest;
    exp_upward_matches_core_math_in_its_rounding_mode: "upward", Upward;
    exp_downward_matches_core_math_in_its_rounding_mode: "downward", Downward;
    exp_toward_zero_matches_core_math_in_its_rounding_mode: "towardzero", TowardZero;
);
