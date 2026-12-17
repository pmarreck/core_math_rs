//! The exception flags: `NAME_status` against the flags the C raises, and the
//! C against a table written from IEEE 754, for each function of the registry
//! (tests/support/functions.rs).
//!
//! `oracle evalf` runs the C with the flags cleared before each call and
//! reads them after it, in the hardware rounding mode named. The port's flags
//! are computed (`Status`), never read from hardware. Two things are held:
//!
//! - on every input of the rounding-mode comparison (CORE-MATH's worst cases,
//!   the special values and the random inputs), the port's result and its
//!   flags are the C's, in each of the four modes. Where the C gives up on an
//!   input (its flags then mean nothing), a port that can give up must give up
//!   too, and is counted in `aborts=`; a port that answers there is a
//!   mismatch, unless MPFR is the reference of the function (`giveup.rs`), in
//!   which case each mode holds its result to MPFR's in that mode;
//! - on the rows of `tests/support/NAME_status.txt`, whose flags were written
//!   by hand from IEEE 754 and from the function's mathematics, the C raises
//!   exactly the table's flags. The port is held to the same table by
//!   `tests/status_tables.rs`. This is what shows that the C's flags are the
//!   right ones to compare with: the compiler could have dropped or moved a
//!   flag-raising operation of the C, and the C's own flags would then
//!   disagree with the table.

use super::StatusPort;
use super::adjudicate::{
    Verdict, judge, mode_index, reference as mpfr_reference_all, require_recorded,
};
use super::cases::case_named;
use super::giveup::{mpfr_reference, mpfr_results};
use super::inputs::Inputs;
use super::run::{
    BAILED, distinct_inputs, environment, hex_float, nan_rule, oracle_slot, run_oracle_words, same,
};
use core_math_rs::{HARDWARE_FMA, Status};

#[path = "../support/status_table.rs"]
mod status_table;

/// How many of the inputs where the C is wrong to print (the environment
/// variable `CORE_MATH_SHOW_DEVIATIONS`, none by default): for reviewing them.
fn show_deviations() -> usize {
    std::env::var("CORE_MATH_SHOW_DEVIATIONS")
        .ok()
        .and_then(|count| count.parse().ok())
        .unwrap_or(0)
}

/// An input on which the port is not the C: its index, and the result and flags
/// of the port and of the C.
type Difference = (usize, (u64, u64), (u64, u64));

/// The flags in the encoding of oracle.c: one bit each, in IEEE 754's order.
const FLAG_BITS: [(Status, u64, &str); 5] = [
    (Status::INVALID, 1, "invalid"),
    (Status::DIVIDE_BY_ZERO, 2, "divide_by_zero"),
    (Status::OVERFLOW, 4, "overflow"),
    (Status::UNDERFLOW, 8, "underflow"),
    (Status::INEXACT, 16, "inexact"),
];

/// `status` in the encoding of oracle.c.
fn word(status: Status) -> u64 {
    FLAG_BITS
        .iter()
        .filter(|(flag, _, _)| status.contains(*flag))
        .fold(0, |word, (_, bit, _)| word | bit)
}

/// The names of the flags in an oracle word, like `overflow|inexact` (`none`
/// for no flag).
fn names(word: u64) -> String {
    let set: Vec<&str> = FLAG_BITS
        .iter()
        .filter(|(_, bit, _)| word & bit != 0)
        .map(|(_, _, name)| *name)
        .collect();
    if set.is_empty() {
        "none".to_string()
    } else {
        set.join("|")
    }
}

/// The flags of the letters of the table ("OX", "-").
fn word_of_letters(letters: &str) -> u64 {
    letters.chars().fold(0, |word, letter| {
        word | match letter {
            '-' => 0,
            'I' => 1,
            'Z' => 2,
            'O' => 4,
            'U' => 8,
            'X' => 16,
            other => panic!("the table has the unknown flag {other}"),
        }
    })
}

/// Compares `port` (the function `name` with status, in the rounding mode
/// `mode`) with the C run in that mode: the result bits (a NaN equals any
/// NaN) and the flags, on every input of the case, printing an
/// `oracle-compare-status` line.
pub fn compare_status(name: &str, mode: &str, port: &StatusPort) {
    let _slot = oracle_slot();
    let case = case_named(name);
    let stride = case.port.arity();
    // The results of a call: each is compared with the flags of the call.
    let outputs = port.outputs();
    assert_eq!(
        port.outputs(),
        case.port.outputs(),
        "the registered function {name} and its case have different numbers of results"
    );
    assert_eq!(
        port.arity(),
        stride,
        "the registered function {name} and its case take different numbers of arguments"
    );
    let oracle = environment("CORE_MATH_ORACLE");
    let Inputs {
        all: inputs,
        worst,
        special,
        random,
    } = Inputs::build(case, &oracle);
    let answers = run_oracle_words(&oracle, &["evalf", mode, name], &inputs);
    assert_eq!(
        answers.len() * stride,
        (outputs + 1) * inputs.len(),
        "the oracle answered a different count"
    );
    // Each result with the flags of its call, as two words: (result, flags).
    let answers: Vec<u64> = answers
        .chunks(outputs + 1)
        .flat_map(|call| (0..outputs).flat_map(move |n| [call[n], call[outputs]]))
        .collect();
    // MPFR's result in the mode for the inputs the C gave up on, when that is
    // what the function is held to there.
    let reference = if mpfr_reference(name) {
        let results: Vec<u64> = answers.chunks(2).map(|pair| pair[0]).collect();
        mpfr_results(&inputs, &results, mode_index(mode))
    } else {
        Default::default()
    };

    let mut mismatches = Vec::new();
    let mut count = 0usize;
    let mut aborts = 0usize;
    let mut raised = [0usize; 5];
    let mut digest = 0xcbf2_9ce4_8422_2325u64;
    // The inputs where the port is not the C: (index, port result and
    // flags, C result and flags), held to MPFR after the loop.
    let mut differing: Vec<Difference> = Vec::new();
    for (k, pair) in answers.chunks(2).enumerate() {
        let (want, want_flags) = (pair[0], pair[1]);
        let arguments = &inputs[(k / outputs) * stride..(k / outputs + 1) * stride];
        let shown = arguments
            .iter()
            .map(|&bits| hex_float(bits))
            .collect::<Vec<_>>()
            .join(",");
        let floats: Vec<f64> = arguments.iter().map(|&bits| f64::from_bits(bits)).collect();
        // BAILED where the port reports an unproven rounding, as the oracle
        // writes it where the C gives up (its flags are then none).
        let (got, got_flags) = match port.call(&floats) {
            Ok((results, status)) => (results[k % outputs].to_bits(), word(status)),
            Err(_) => (BAILED, 0),
        };
        // The NaN rule (BAILED, a NaN, is no result).
        if got != BAILED
            && let Some(required) = nan_rule(arguments, got)
        {
            count += 1;
            if mismatches.len() < 10 {
                mismatches.push(format!(
                    "NAN BITS {name} mode={mode}: x={shown} port={got:#018x} the rule's={required:#018x}"
                ));
            }
        }
        for (n, (_, bit, _)) in FLAG_BITS.iter().enumerate() {
            raised[n] += usize::from(want_flags & bit != 0);
        }
        // A NaN is equal to every NaN (BAILED included, as the digest has it);
        // digest it as one.
        let canonical = if f64::from_bits(got).is_nan() {
            0x7ff8_0000_0000_0000
        } else {
            got
        };
        for part in [canonical, got_flags] {
            digest = (digest ^ part).wrapping_mul(0x0000_0100_0000_01b3);
        }
        let problem = if want == BAILED {
            aborts += 1;
            match (got == BAILED, reference.get(&k)) {
                (true, _) => None,
                (false, Some(&correct)) if same(got, correct) => None,
                (false, Some(&correct)) => Some(format!(
                    "port={got:#018x} where the C gives up and MPFR rounds to {correct:#018x}"
                )),
                (false, None) => Some(format!(
                    "port={got:#018x} {} where the C gives up",
                    names(got_flags)
                )),
            }
        } else if got == BAILED {
            Some(format!(
                "the port gives up where CORE-MATH={want:#018x} {}",
                names(want_flags)
            ))
        } else if !same(got, want) || got_flags != want_flags {
            differing.push((k, (got, got_flags), (want, want_flags)));
            None
        } else {
            None
        };
        if let Some(problem) = problem {
            count += 1;
            if mismatches.len() < 10 {
                mismatches.push(format!(
                    "STATUS MISMATCH {name} mode={mode}: x={shown} {problem}"
                ));
            }
        }
    }
    // MPFR decides each difference: the port's result and flags must be the
    // correctly rounded result and IEEE 754's flags, and the C's not.
    let mut c_wrong_result = 0usize;
    let mut c_wrong_flags = 0usize;
    // The flags the C raised and IEEE 754 does not, and those it did not
    // raise and IEEE 754 does, by flag.
    let mut c_extra = [0usize; 5];
    let mut c_missing = [0usize; 5];
    let inputs_of: Vec<Vec<u64>> = differing
        .iter()
        .map(|&(k, _, _)| inputs[(k / outputs) * stride..(k / outputs + 1) * stride].to_vec())
        .collect();
    let adjudicated = mpfr_reference_all(name, &inputs_of);
    let column = mode_index(mode);
    for (n, &(k, port_answer, c_answer)) in differing.iter().enumerate() {
        let shown = inputs[(k / outputs) * stride..(k / outputs + 1) * stride]
            .iter()
            .map(|&bits| hex_float(bits))
            .collect::<Vec<_>>()
            .join(",");
        let describe = |(result, flags): (u64, u64)| format!("{result:#018x} {}", names(flags));
        let correct = adjudicated.as_ref().map(|all| all[n][column]);
        match judge(port_answer, c_answer, correct) {
            Verdict::CIsWrong { result, flags } => {
                let correct = correct.unwrap();
                c_wrong_result += usize::from(result);
                c_wrong_flags += usize::from(flags);
                for (n, (_, bit, _)) in FLAG_BITS.iter().enumerate() {
                    c_extra[n] += usize::from(c_answer.1 & !correct.1 & bit != 0);
                    c_missing[n] += usize::from(correct.1 & !c_answer.1 & bit != 0);
                }
                if n < show_deviations() {
                    println!(
                        "oracle-deviation {name} mode={mode} x={shown} port={} CORE-MATH={}",
                        describe(port_answer),
                        describe(c_answer)
                    );
                }
            }
            Verdict::Unconfirmed => {
                count += 1;
                if mismatches.len() < 10 {
                    mismatches.push(format!(
                        "STATUS MISMATCH {name} mode={mode}: x={shown} port={} CORE-MATH={} MPFR={}",
                        describe(port_answer),
                        describe(c_answer),
                        correct.map_or("not available".to_string(), describe)
                    ));
                }
            }
        }
    }
    // The classes of the wrong flags, each by flag, where there are any.
    let mut classes = String::new();
    let mut found: Vec<(String, usize)> = vec![
        ("c_wrong_result".to_string(), c_wrong_result),
        ("c_wrong_flags".to_string(), c_wrong_flags),
    ];
    for (n, (_, _, flag)) in FLAG_BITS.iter().enumerate() {
        for (kind, counts) in [("extra", &c_extra), ("missing", &c_missing)] {
            found.push((format!("c_{kind}_{flag}"), counts[n]));
            if counts[n] != 0 {
                classes += &format!(" c_{kind}_{flag}={}", counts[n]);
            }
        }
    }
    // A function that cannot give up has no `aborts` to report.
    let gave_up = if port.can_give_up() {
        format!(" aborts={aborts}")
    } else {
        String::new()
    };
    println!(
        "oracle-compare-status {name} mode={mode} hardware_fma={HARDWARE_FMA} worst_cases={} special={} random={} total={} distinct={} mismatches={count}{gave_up} c_wrong_result={c_wrong_result} c_wrong_flags={c_wrong_flags}{classes} invalid={} divide_by_zero={} overflow={} underflow={} inexact={} digest={digest:016x}",
        worst / stride,
        special / stride,
        random / stride,
        answers.len() / 2 / outputs,
        distinct_inputs(&inputs, stride),
        raised[0],
        raised[1],
        raised[2],
        raised[3],
        raised[4],
    );
    assert!(
        count == 0,
        "{count} of {} results differ from CORE-MATH's (result bits or exception flags):\n{}",
        answers.len() / 2,
        mismatches.join("\n")
    );
    require_recorded(name, "status", mode, &found);
}

/// The C's flags on the rows of the table of `name`, in each of the four
/// modes.
pub fn check_c_against_table(name: &str) {
    let arity = case_named(name).port.arity();
    // Words per call: the results and then the flags.
    let words = case_named(name).port.outputs() + 1;
    let oracle = environment("CORE_MATH_ORACLE");
    let rows = status_table::rows(name, arity);
    let inputs: Vec<u64> = rows.iter().flat_map(|row| row.bits.clone()).collect();
    let mut wrong = Vec::new();
    let mut differing = 0usize;
    for (column, mode) in status_table::MODES.iter().enumerate() {
        let answers = run_oracle_words(&oracle, &["evalf", mode, name], &inputs);
        assert_eq!(answers.len(), words * rows.len());
        for (k, row) in rows.iter().enumerate() {
            let want = word_of_letters(row.flags[column]);
            let got = answers[words * k + words - 1];
            // The C differs from the table in its flags, or in its result where
            // the table gives one.
            let wrong_result =
                row.values[column].is_some_and(|value| !same(answers[words * k], value));
            let differs = got != want || wrong_result;
            let known = row.c_differs.contains(mode);
            differing += usize::from(differs);
            let shown: Vec<String> = row
                .bits
                .iter()
                .map(|bits| format!("{bits:#018x}"))
                .collect();
            if differs && !known {
                wrong.push(format!(
                    "{} (x={}) in the {mode} mode: the C raised {} and returned {:#018x}, IEEE 754 requires {} and {}",
                    row.name,
                    shown.join(","),
                    names(got),
                    answers[words * k],
                    names(want),
                    row.values[column].map_or("any result".to_string(), |v| format!("{v:#018x}"))
                ));
            } else if !differs && known {
                wrong.push(format!(
                    "{} (x={}) in the {mode} mode: the C is listed as differing from IEEE 754 (`#! c_differs`) and no longer does",
                    row.name,
                    shown.join(",")
                ));
            }
        }
    }
    println!(
        "oracle-table {name} rows={} modes={} mismatches={} c_differs={differing}",
        rows.len(),
        status_table::MODES.len(),
        wrong.len()
    );
    assert!(
        wrong.is_empty(),
        "{} of {} table entries differ from IEEE 754's flags in the C:\n{}",
        wrong.len(),
        rows.len() * status_table::MODES.len(),
        wrong.join("\n")
    );
}

/// `evalm` and `evalf` serve the functions of two arguments (the modes and
/// the status of pow and atan2 are compared through them): the arguments are
/// read in pairs, the rounding mode is set before the calls, and the flags are
/// those of each call alone.
#[test]
fn the_oracle_serves_functions_of_two_arguments_in_each_mode_with_flags() {
    let oracle = environment("CORE_MATH_ORACLE");
    // 10^400 overflows; (-8)^(1/3) is not a real number; 2^3 is exact.
    let pairs = [
        (10.0f64, 400.0f64),
        (-8.0, 1.0 / 3.0),
        (2.0, 3.0),
        (10.0, 400.0),
    ];
    let words: Vec<u64> = pairs
        .iter()
        .flat_map(|&(x, y)| [x.to_bits(), y.to_bits()])
        .collect();
    // (mode, the result of 10^400)
    for (mode, overflow) in [
        ("nearest", f64::INFINITY),
        ("upward", f64::INFINITY),
        ("downward", f64::MAX),
        ("towardzero", f64::MAX),
    ] {
        let plain = run_oracle_words(&oracle, &["evalm", mode, "pow"], &words);
        let flagged = run_oracle_words(&oracle, &["evalf", mode, "pow"], &words);
        assert_eq!(plain.len(), pairs.len(), "{mode}: one result per pair");
        assert_eq!(
            flagged.len(),
            2 * pairs.len(),
            "{mode}: a result and flags per pair"
        );
        for k in [0, 3] {
            assert_eq!(plain[k], overflow.to_bits(), "{mode}: 10^400");
            assert_eq!(flagged[2 * k], plain[k], "{mode}: evalf and evalm agree");
            assert_eq!(
                flagged[2 * k + 1] & 20,
                20,
                "{mode}: 10^400 raises overflow and inexact: {}",
                names(flagged[2 * k + 1])
            );
        }
        assert!(f64::from_bits(plain[1]).is_nan(), "{mode}: (-8)^(1/3)");
        assert_eq!(flagged[3] & 1, 1, "{mode}: (-8)^(1/3) is invalid");
        assert_eq!(plain[2], 8.0f64.to_bits(), "{mode}: 2^3");
        // The flags of a call are its own: the repeated 10^400 raises what the first did.
        assert_eq!(
            flagged[1], flagged[7],
            "{mode}: flags are cleared before each call"
        );
    }
}
