//! The exception flags: `exp_status` against the flags the C raises, and the
//! C against a table written from IEEE 754.
//!
//! `oracle evalf` runs the C with the flags cleared before each call and
//! reads them after it, in the hardware rounding mode named. The port's flags
//! are computed (`Status`), never read from hardware. Two things are held:
//!
//! - on every input of the rounding-mode comparison (CORE-MATH's worst cases,
//!   the special values and the random inputs), the port's result and its
//!   flags are the C's, in each of the four modes;
//! - on the rows of `tests/support/exp_status.txt`, whose flags were written
//!   by hand from IEEE 754 and from exp's mathematics, the C raises exactly
//!   the table's flags. The port is held to the same table by
//!   `tests/exp_status.rs`. This is what shows that the C's flags are the
//!   right ones to compare with: the compiler could have dropped or moved a
//!   flag-raising operation of the C, and the C's own flags would then
//!   disagree with the table.

use super::cases::CASES;
use super::inputs::Inputs;
use super::run::{environment, hex_float, run_oracle, same, write_words};
use core_math_rs::{HARDWARE_FMA, Status};
use std::fs;

#[path = "../support/status_table.rs"]
mod status_table;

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

/// Compares `exp_status` in the rounding mode `mode` with the C run in it:
/// the result bits (a NaN equals any NaN) and the flags, on every input of
/// the case, printing an `oracle-compare-status` line.
pub fn compare_status(mode: &str, port: fn(f64) -> (f64, Status)) {
    let case = CASES.iter().find(|case| case.name == "exp").unwrap();
    let oracle = environment("CORE_MATH_ORACLE");
    let work = std::env::temp_dir().join(format!(
        "core-math-rs-exp-status-{mode}-{}",
        std::process::id()
    ));
    fs::create_dir_all(&work).unwrap();
    let results = work.join("results");
    let Inputs {
        all: inputs,
        worst,
        special,
        random,
        file,
    } = Inputs::build(case, &oracle, &work);
    let answers = run_oracle(&oracle, &["evalf", mode, "exp"], &file, &results);
    fs::remove_dir_all(&work).unwrap();
    assert_eq!(
        answers.len(),
        2 * inputs.len(),
        "the oracle answered a different count"
    );

    let mut mismatches = Vec::new();
    let mut count = 0usize;
    let mut raised = [0usize; 5];
    let mut digest = 0xcbf2_9ce4_8422_2325u64;
    for (k, &bits) in inputs.iter().enumerate() {
        let (want, want_flags) = (answers[2 * k], answers[2 * k + 1]);
        let (result, status) = port(f64::from_bits(bits));
        let (got, got_flags) = (result.to_bits(), word(status));
        for (n, (_, bit, _)) in FLAG_BITS.iter().enumerate() {
            raised[n] += usize::from(want_flags & bit != 0);
        }
        // A NaN is equal to every NaN; digest it as one.
        let canonical = if result.is_nan() {
            0x7ff8_0000_0000_0000
        } else {
            got
        };
        for part in [canonical, got_flags] {
            digest = (digest ^ part).wrapping_mul(0x0000_0100_0000_01b3);
        }
        if !same(got, want) || got_flags != want_flags {
            count += 1;
            if mismatches.len() < 10 {
                mismatches.push(format!(
                    "STATUS MISMATCH exp mode={mode}: x={} port={got:#018x} {} CORE-MATH={want:#018x} {}",
                    hex_float(bits),
                    names(got_flags),
                    names(want_flags)
                ));
            }
        }
    }
    println!(
        "oracle-compare-status exp mode={mode} hardware_fma={HARDWARE_FMA} worst_cases={worst} special={special} random={random} total={} mismatches={count} invalid={} divide_by_zero={} overflow={} underflow={} inexact={} digest={digest:016x}",
        inputs.len(),
        raised[0],
        raised[1],
        raised[2],
        raised[3],
        raised[4],
    );
    assert!(
        count == 0,
        "{count} of {} results differ from CORE-MATH's (result bits or exception flags):\n{}",
        inputs.len(),
        mismatches.join("\n")
    );
}

/// The C's flags on the rows of the table, in each of the four modes.
#[test]
fn core_math_c_raises_the_flags_of_ieee_754_on_the_table() {
    let oracle = environment("CORE_MATH_ORACLE");
    let work = std::env::temp_dir().join(format!("core-math-rs-exp-table-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let rows = status_table::rows();
    let inputs: Vec<u64> = rows.iter().map(|row| row.bits).collect();
    let file = work.join("inputs");
    write_words(&file, &inputs);
    let mut wrong = Vec::new();
    for (column, mode) in status_table::MODES.iter().enumerate() {
        let answers = run_oracle(
            &oracle,
            &["evalf", mode, "exp"],
            &file,
            &work.join("results"),
        );
        assert_eq!(answers.len(), 2 * rows.len());
        for (k, row) in rows.iter().enumerate() {
            let want = word_of_letters(row.flags[column]);
            let got = answers[2 * k + 1];
            if got != want {
                wrong.push(format!(
                    "{} (x={:#018x}) in the {mode} mode: the C raised {}, IEEE 754 requires {}",
                    row.name,
                    row.bits,
                    names(got),
                    names(want)
                ));
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
    println!(
        "oracle-table exp rows={} modes={} mismatches={}",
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
