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

mod cases;
mod extras;

use cases::CASES;
use core_math_rs::{HARDWARE_FMA, RoundingUnproven};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Inputs of each random kind per function: three kinds, 12 million inputs.
const RANDOM_PER_KIND: usize = 4_000_000;

/// splitmix64, so that the inputs are the same on every run.
pub struct Rng(u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1) with 53 random bits.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// What the oracle writes for an input on which the C function gave up.
const BAILED: u64 = 0x7ff0_dead_0c0d_e001;

pub const SIGN: u64 = 1 << 63;
pub const MANTISSA: u64 = (1 << 52) - 1;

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

/// Whether tests/oracle/functions.txt marks the function `continues`: its C,
/// built with an `exit` that returns (tests/oracle/continue.h), finishes the
/// conversion it gave up on, and the check builds it into the oracle of
/// `CORE_MATH_CONTINUE_ORACLE`. The port's approximations must then be that
/// C's results.
fn continues(name: &str) -> bool {
    include_str!("functions.txt").lines().any(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        fields.first() == Some(&name) && fields.get(2) == Some(&"continues")
    })
}

/// The functions whose give-up inputs the port answers, held to MPFR's
/// correctly rounded result (the `CORE_MATH_MPFR_ATAN2` program).
fn mpfr_reference(name: &str) -> bool {
    name == "atan2"
}

/// MPFR's atan2 in round-to-nearest, as bits, for each input on which the C
/// gave up (`expected` is `BAILED`), by the index of the input.
fn mpfr_nearest(inputs: &[u64], expected: &[u64]) -> HashMap<usize, u64> {
    let bailed: Vec<usize> = (0..expected.len())
        .filter(|&k| expected[k] == BAILED)
        .collect();
    let mut child = Command::new(environment("CORE_MATH_MPFR_ATAN2"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for &k in &bailed {
        writeln!(stdin, "{:016x} {:016x}", inputs[2 * k], inputs[2 * k + 1]).unwrap();
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "the MPFR program failed");
    let text = String::from_utf8(output.stdout).unwrap();
    let nearest: Vec<u64> = text
        .lines()
        .map(|line| u64::from_str_radix(line.split_whitespace().nth(2).unwrap(), 16).unwrap())
        .collect();
    assert_eq!(
        nearest.len(),
        bailed.len(),
        "the MPFR program answered a different count"
    );
    bailed.into_iter().zip(nearest).collect()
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

fn environment(name: &str) -> PathBuf {
    match std::env::var_os(name) {
        Some(value) => PathBuf::from(value),
        None => panic!("{name} is not set: run these tests through tests/core-math/check.sh"),
    }
}

/// `bits` and its `radius` neighbors on each side, and the same of the
/// negative number.
pub fn around(inputs: &mut Vec<u64>, bits: u64, radius: u64) {
    for delta in 0..=radius {
        for center in [bits & !SIGN, bits | SIGN] {
            inputs.push(center.wrapping_add(delta));
            inputs.push(center.wrapping_sub(delta));
        }
    }
}

/// Whether the special values of one argument of a function of two arguments
/// include this exponent: their product is the special inputs, so only the
/// extremes, the neighborhood of 1 (2^-31 to 2^31) and every 16th exponent
/// between them.
fn thin_exponent(exponent: u64) -> bool {
    !(4..0x7fc).contains(&exponent) || (0x3e0..=0x420).contains(&exponent) || exponent % 16 == 0
}

/// The special values of one argument. With `thin` (for a function of two
/// arguments) only the exponents of `thin_exponent` and the neighbors of each
/// threshold within 2 ulps are kept, so that their product stays small.
fn special_values(case: &Case, exponent_radius: u64, integers: u32, thin: bool) -> Vec<u64> {
    let mut inputs = vec![0, SIGN];
    // Every exponent with the mantissas that sit at the edges of its range.
    for exponent in (0..=0x7ffu64).filter(|&e| !thin || thin_exponent(e)) {
        for mantissa in [
            0,
            1,
            2,
            0x4_0000_0000_0000,
            0x8_0000_0000_0000,
            MANTISSA - 1,
            MANTISSA,
        ] {
            let bits = exponent << 52 | mantissa;
            inputs.push(bits);
            inputs.push(bits | SIGN);
        }
        around(&mut inputs, exponent << 52, exponent_radius);
    }
    // Quiet and signaling NaNs with payloads, both signs.
    for bits in [
        0x7ff0_0000_0000_0001,
        0x7ff4_0000_0000_0000,
        0x7ff8_0000_0000_0000,
        0x7ff8_0000_0000_0001,
        0x7fff_ffff_ffff_ffff,
    ] {
        inputs.push(bits);
        inputs.push(bits | SIGN);
    }
    // The integers and their reciprocals.
    for n in 1..=integers {
        let x = f64::from(n);
        for value in [x, 1.0 / x, x + 0.5, 0.5 - 1.0 / (x + 1.0)] {
            inputs.push(value.to_bits());
            inputs.push((-value).to_bits());
        }
    }
    for &bits in case.thresholds {
        around(&mut inputs, bits, if thin { 2 } else { 64 });
    }
    inputs
}

/// The special inputs: the special values for one argument, or their
/// product (thinned to fewer exponent neighbors) for two.
fn special_inputs(case: &Case) -> Vec<u64> {
    match case.port.arity() {
        1 => {
            let mut inputs = special_values(case, 8, 4096, false);
            (case.extra)(&mut inputs);
            inputs
        }
        _ => {
            let mut values = special_values(case, 0, 40, true);
            values.sort_unstable();
            values.dedup();
            let mut inputs = Vec::with_capacity(2 * values.len() * values.len());
            for &x in &values {
                for &y in &values {
                    inputs.push(x);
                    inputs.push(y);
                }
            }
            (case.extra)(&mut inputs);
            inputs
        }
    }
}

fn name_seed(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, byte| {
        (h ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn random_inputs(case: &Case) -> Vec<u64> {
    let stride = case.port.arity();
    let mut rng = Rng(0x434f_5245_4d41_5448 ^ name_seed(case.name));
    let mut inputs = Vec::with_capacity(3 * stride * RANDOM_PER_KIND);
    let sign = |rng: &mut Rng| {
        if case.positive {
            0
        } else {
            rng.next_u64() & SIGN
        }
    };
    // Uniform bit patterns: every exponent equally likely.
    for _ in 0..RANDOM_PER_KIND * stride {
        let bits = rng.next_u64();
        inputs.push(if case.positive { bits & !SIGN } else { bits });
    }
    // Uniform exponents of the range that matters, random mantissas.
    let (low, high) = case.exponents;
    for _ in 0..RANDOM_PER_KIND * stride {
        let exponent = low + rng.next_u64() % (high - low + 1);
        inputs.push(sign(&mut rng) | exponent << 52 | (rng.next_u64() & MANTISSA));
    }
    // Uniform values of an interval.
    let (low, high) = case.interval;
    for _ in 0..RANDOM_PER_KIND * stride {
        inputs.push((low + (high - low) * rng.unit()).to_bits());
    }
    inputs
}

fn bits_of(bytes: &[u8]) -> Vec<u64> {
    let (words, rest) = bytes.as_chunks::<8>();
    assert!(
        rest.is_empty(),
        "the oracle wrote a partial word: {} bytes, the end of them: {:?}",
        bytes.len(),
        String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(200)..])
    );
    words.iter().map(|word| u64::from_ne_bytes(*word)).collect()
}

/// Runs the oracle with `args` and the file `input` as its standard input; its
/// results come back through the file `results`, which it writes and nothing
/// else does. What the C prints on standard output and error is captured
/// apart, and shown when the run fails.
fn run_oracle(oracle: &PathBuf, args: &[&str], input: &PathBuf, results: &PathBuf) -> Vec<u64> {
    let output = Command::new(oracle)
        .args(args)
        .arg(results)
        .stdin(File::open(input).unwrap())
        .output()
        .unwrap();
    let log = [&output.stdout[..], &output.stderr[..]].concat();
    let tail = &log[log.len().saturating_sub(600)..];
    assert!(
        output.status.success(),
        "the oracle failed: {:?}; the end of its output: {}",
        output.status,
        String::from_utf8_lossy(tail)
    );
    bits_of(&fs::read(results).unwrap())
}

/// `bits` as a C hexadecimal floating-point literal (`%a`), as the files of
/// CORE-MATH write them.
fn hex_float(bits: u64) -> String {
    let value = f64::from_bits(bits);
    if value.is_nan() {
        return "nan".to_string();
    }
    let sign = if bits & SIGN != 0 { "-" } else { "" };
    if value.is_infinite() {
        return format!("{sign}inf");
    }
    let exponent = ((bits >> 52) & 0x7ff) as i64;
    let mantissa = bits & MANTISSA;
    let digits = format!("{mantissa:013x}");
    let digits = digits.trim_end_matches('0');
    let point = if digits.is_empty() { "" } else { "." };
    if exponent == 0 && mantissa == 0 {
        return format!("{sign}0x0p+0");
    }
    let (lead, exponent) = if exponent == 0 {
        (0, -1022)
    } else {
        (1, exponent - 1023)
    };
    format!("{sign}0x{lead}{point}{digits}p{exponent:+}")
}

fn is_nan(bits: u64) -> bool {
    f64::from_bits(bits).is_nan()
}

fn compare(case: &Case) {
    compare_in(case, None);
}

/// Compares the port with the C, which runs in the hardware rounding mode
/// `mode` (`nearest`, `upward`, `downward` or `towardzero`) when there is one,
/// and otherwise as it starts (to nearest).
fn compare_in(case: &Case, mode: Option<&str>) {
    let oracle = environment("CORE_MATH_ORACLE");
    let worst_cases = environment("CORE_MATH_WORST_CASES")
        .join(case.name)
        .join(format!("{}.wc", case.name));
    let work = std::env::temp_dir().join(format!(
        "core-math-rs-{}-{}-{}",
        case.name,
        mode.unwrap_or("default"),
        std::process::id()
    ));
    fs::create_dir_all(&work).unwrap();
    let stride = case.port.arity();

    let results = work.join("results");
    let wc = run_oracle(
        &oracle,
        &[if stride == 1 { "parse" } else { "parse2" }],
        &worst_cases,
        &results,
    );
    let special = special_inputs(case);
    let random = random_inputs(case);
    assert!(
        random.len() / stride >= 10_000_000,
        "the random inputs are too few: {}",
        random.len() / stride
    );
    let mut inputs = wc.clone();
    inputs.extend(&special);
    inputs.extend(&random);

    let input_file = work.join("inputs");
    let mut writer = BufWriter::new(File::create(&input_file).unwrap());
    for bits in &inputs {
        writer.write_all(&bits.to_ne_bytes()).unwrap();
    }
    writer.flush().unwrap();
    drop(writer);
    let expected = match mode {
        None => run_oracle(&oracle, &["eval", case.name], &input_file, &results),
        Some(mode) => run_oracle(&oracle, &["evalm", mode, case.name], &input_file, &results),
    };
    // MPFR's result for the inputs the C gave up on.
    let reference = if mpfr_reference(case.name) {
        mpfr_nearest(&inputs, &expected)
    } else {
        HashMap::new()
    };
    // The C finishing the conversion it gave up on, where it can (`continues`).
    let continued = (mode.is_none() && continues(case.name)).then(|| {
        let oracle = environment("CORE_MATH_CONTINUE_ORACLE");
        run_oracle(&oracle, &["eval", case.name], &input_file, &results)
    });
    fs::remove_dir_all(&work).unwrap();
    assert_eq!(
        expected.len() * stride,
        inputs.len(),
        "the oracle answered a different count"
    );

    let mut mismatches = Vec::new();
    let mut count = 0usize;
    let mut mismatch = |line: String| {
        count += 1;
        if mismatches.len() < 10 {
            mismatches.push(line);
        }
    };
    let arguments = |k: usize| -> String {
        inputs[k * stride..(k + 1) * stride]
            .iter()
            .map(|bits| format!("{bits:#018x}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut aborts = 0usize;
    let mut digest = 0xcbf2_9ce4_8422_2325u64;
    for (k, &want) in expected.iter().enumerate() {
        let x = f64::from_bits(inputs[k * stride]);
        let y = || f64::from_bits(inputs[k * stride + 1]);
        // BAILED where the port reports an unproven rounding, as the oracle
        // writes it where the C gives up.
        let got = match case.port {
            Port::One(port) => port(x).to_bits(),
            Port::Two(port) => port(x, y()).to_bits(),
            Port::TryTwo(fallible, total) => {
                let (got, value) = match fallible(x, y()) {
                    Ok(value) => (value.to_bits(), value.to_bits()),
                    Err(error) => (BAILED, error.approximation().to_bits()),
                };
                let total = total(x, y()).to_bits();
                if !same(total, value) {
                    mismatch(format!(
                        "TOTAL FORM {}: x={} total={total:#018x} fallible={value:#018x}",
                        case.name,
                        arguments(k)
                    ));
                }
                got
            }
        };
        if want == BAILED {
            // The C gave up on this input (see oracle.c): the port must
            // report it where the C gives up, and nowhere else, unless
            // MPFR's result is the reference, which it must return.
            aborts += 1;
            let group = if k < wc.len() / stride {
                "worst"
            } else if k < (wc.len() + special.len()) / stride {
                "special"
            } else {
                "random"
            };
            let args: Vec<String> = inputs[k * stride..(k + 1) * stride]
                .iter()
                .map(|&bits| hex_float(bits))
                .collect();
            println!("oracle-abort {} {group} {}", case.name, args.join(","));
        }
        // A NaN is equal to every NaN; digest it as one.
        let canonical = if is_nan(got) {
            0x7ff8_0000_0000_0000
        } else {
            got
        };
        // Where the C gives up the digest takes BAILED (a NaN, so digested as
        // one), as it did when the port reported those inputs, so that it
        // stays comparable with earlier runs: MPFR's reference holds the
        // port's result there.
        let digested = if want == BAILED {
            0x7ff8_0000_0000_0000
        } else {
            canonical
        };
        digest = (digest ^ digested).wrapping_mul(0x0000_0100_0000_01b3);
        let target = reference.get(&k).copied().unwrap_or(want);
        // BAILED is a NaN, but only BAILED matches it.
        let differs = if target == BAILED || got == BAILED {
            got != target
        } else {
            !same(got, target)
        };
        if differs && got == BAILED && target != BAILED {
            mismatch(format!(
                "UNPROVEN {}: x={} the port gives up where MPFR rounds to {target:#018x}",
                case.name,
                arguments(k)
            ));
        } else if differs {
            mismatch(format!(
                "MISMATCH {}: x={} port={got:#018x} CORE-MATH={want:#018x} reference={target:#018x}",
                case.name,
                arguments(k)
            ));
        }
    }
    // The C finishing its conversion where it gave up agrees with the oracle
    // everywhere else; where it gave up, count its approximations that MPFR's
    // correctly rounded result does not equal (a conversion that cannot tell
    // which side of a midpoint the value is on may be off by one).
    let mut continuing_differs = 0usize;
    if let Some(continued) = &continued {
        assert_eq!(
            continued.len(),
            expected.len(),
            "the continuing oracle answered a different count"
        );
        for (k, (&finished, &want)) in continued.iter().zip(&expected).enumerate() {
            if want != BAILED && !same(finished, want) {
                mismatch(format!(
                    "CONTINUING C {}: x={} continuing={finished:#018x} CORE-MATH={want:#018x}",
                    case.name,
                    arguments(k)
                ));
            }
        }
        for (&k, &correct) in &reference {
            continuing_differs += usize::from(!same(continued[k], correct));
        }
    }
    let label = match mode {
        None => format!("oracle-compare {}", case.name),
        Some(mode) => format!("oracle-compare-rounding {} mode={mode}", case.name),
    };
    println!(
        "{label} hardware_fma={HARDWARE_FMA} worst_cases={} special={} random={} total={} mismatches={count} aborts={aborts} mpfr_checked={} continuing_differs={continuing_differs} digest={digest:016x}",
        wc.len() / stride,
        special.len() / stride,
        random.len() / stride,
        expected.len(),
        reference.len()
    );
    assert!(
        count == 0,
        "{count} of {} results differ from CORE-MATH's:\n{}",
        expected.len(),
        mismatches.join("\n")
    );
}

/// Whether two results are equal: the same bits, or both NaN.
fn same(a: u64, b: u64) -> bool {
    a == b || (is_nan(a) && is_nan(b))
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
    let mut writer = BufWriter::new(File::create(&input_file).unwrap());
    for bits in &inputs {
        writer.write_all(&bits.to_ne_bytes()).unwrap();
    }
    writer.flush().unwrap();
    drop(writer);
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

rounding_tests!(
    exp_nearest_matches_core_math_in_its_rounding_mode: "nearest", Nearest;
    exp_upward_matches_core_math_in_its_rounding_mode: "upward", Upward;
    exp_downward_matches_core_math_in_its_rounding_mode: "downward", Downward;
    exp_toward_zero_matches_core_math_in_its_rounding_mode: "towardzero", TowardZero;
);
