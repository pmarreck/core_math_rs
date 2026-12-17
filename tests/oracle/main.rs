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
//! correctly rounded atan2 in the mode of the run (`tests/mpfr/atan2.c`, run
//! through `CORE_MATH_MPFR_ATAN2`, which gives all four). MPFR is an independent reference that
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
//! Where the port and the C differ and MPFR shows the port to be right (the
//! correctly rounded result, IEEE 754's flags) and the C wrong, the input is
//! counted, by class, in `c_wrong_result` and `c_wrong_flags` of the line,
//! and the counts must be those of `deviations.txt` (`adjudicate`). Any other
//! difference fails.
//!
//! The harness is split by purpose: `inputs` (what is compared), `run` (the
//! oracle program and small helpers), `giveup` (the inputs the C gives up
//! on), `compare` (the bit-for-bit comparison), `status` (the flags) and
//! `adjudicate` (MPFR's verdict where they differ).

mod adjudicate;
mod cases;
mod compare;
mod extras;
#[macro_use]
#[path = "../support/functions.rs"]
mod functions;
#[macro_use]
mod generated;
mod giveup;
mod inputs;
#[path = "../support/ports.rs"]
mod ports;
mod run;
mod status;

use cases::case_named;
use compare::compare;
pub use inputs::{MANTISSA, Rng, SIGN, around};
pub use ports::{Port, StatusPort};
use run::{BAILED, environment, run_oracle_words, same};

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
    let mut rng = Rng(0x4348_4154_5459);
    let mut inputs: Vec<u64> = (0..100_000).map(|_| rng.next_u64()).collect();
    inputs.push(13.0f64.to_bits());
    let got = run_oracle_words(&oracle, &["eval", "chatty"], &inputs);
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
            compare(case_named(name));
        }
    )*};
}

oracle_tests!(
    cbrt_matches_core_math,
    log1p_matches_core_math,
    log2p1_matches_core_math,
    log10p1_matches_core_math,
    rsqrt_matches_core_math,
    pow_matches_core_math,
    sinpi_matches_core_math,
    cospi_matches_core_math,
    tanpi_matches_core_math,
    hypot_matches_core_math,
    exp2m1_matches_core_math,
    exp10m1_matches_core_math,
    sincos_matches_core_math,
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
    exp2_matches_core_math,
    exp10_matches_core_math,
    expm1_matches_core_math,
    acos_matches_core_math,
    asin_matches_core_math,
    atan2_matches_core_math,
    atanpi_matches_core_math,
    asinpi_matches_core_math,
    acospi_matches_core_math,
    atan2pi_matches_core_math,
    tgamma_matches_core_math,
    lgamma_matches_core_math,
);

// The tests of the functions with rounding modes and exception status, one
// set per line of the registry (tests/support/functions.rs).
for_each_function!(generated_tests);
