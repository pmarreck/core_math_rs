//! The comparison of each binary16 port with the C, bit for bit, in each
//! rounding mode (`NAME_with` against the C run under `fesetround`, `oracle16
//! evalm`), of `NAME_status` with the result and the flags the C raises
//! (`oracle16 evalf`), of the C with the table of IEEE 754's flags, and of both
//! with MPFR, correctly rounded in each mode, on every input. Where the port
//! and the C differ, MPFR decides (tests/mpfr/univariate16.c, run through
//! `CORE_MATH_ADJUDICATOR_NAME`): the difference is accepted only if the port
//! is MPFR's and the C is not, and then it is counted (`c_wrong_result`,
//! `c_wrong_flags`) and must be what `tests/oracle16/deviations.txt` records.

use super::run::{
    all_inputs, environment, hex_float, is_nan, nan_rule, oracle_slot, run_oracle_words, same,
};
use super::{Port16, StatusPort16};
use core_math_rs::{HARDWARE_FMA, Status};
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

#[path = "../support/status_table16.rs"]
mod status_table16;
use status_table16::{MODES, rows};

/// The flags in the encoding of oracle16.c: one bit each, in IEEE 754's order.
const FLAG_BITS: [(Status, u16, &str); 5] = [
    (Status::INVALID, 1, "invalid"),
    (Status::DIVIDE_BY_ZERO, 2, "divide_by_zero"),
    (Status::OVERFLOW, 4, "overflow"),
    (Status::UNDERFLOW, 8, "underflow"),
    (Status::INEXACT, 16, "inexact"),
];

fn word(status: Status) -> u16 {
    FLAG_BITS
        .iter()
        .filter(|(flag, _, _)| status.contains(*flag))
        .fold(0, |word, (_, bit, _)| word | bit)
}

/// The names of the flags in an oracle word, like `overflow|inexact` (`none`
/// for no flag).
fn names(word: u16) -> String {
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
fn word_of_letters(letters: &str) -> u16 {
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

fn mode_index(mode: &str) -> usize {
    MODES
        .iter()
        .position(|&name| name == mode)
        .unwrap_or_else(|| panic!("unknown rounding mode {mode}"))
}

/// What MPFR says for each of the `inputs`: the result bits and the flags in
/// each of the four modes, or none where check.sh built no program.
fn reference(name: &str, inputs: &[u16]) -> Option<Vec<[(u16, u16); 4]>> {
    if inputs.is_empty() {
        return Some(Vec::new());
    }
    let program = std::env::var_os(format!("CORE_MATH_ADJUDICATOR_{}", name.to_uppercase()))?;
    let mut child = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let lines: Vec<String> = inputs.iter().map(|bits| format!("{bits:04x}\n")).collect();
    let writer = std::thread::spawn(move || {
        for line in lines {
            stdin.write_all(line.as_bytes()).unwrap();
        }
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success(), "the MPFR program of {name} failed");
    let text = String::from_utf8(output.stdout).unwrap();
    let answers: Vec<[(u16, u16); 4]> = text
        .lines()
        .map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(fields.len(), 9, "the MPFR program wrote {line}");
            let mut answer = [(0, 0); 4];
            for (mode, slot) in answer.iter_mut().enumerate() {
                *slot = (
                    u16::from_str_radix(fields[1 + 2 * mode], 16).unwrap(),
                    fields[2 + 2 * mode].parse().unwrap(),
                );
            }
            answer
        })
        .collect();
    assert_eq!(
        answers.len(),
        inputs.len(),
        "the MPFR program answered a different count"
    );
    Some(answers)
}

/// The counts that `tests/oracle16/deviations.txt` records for `name`, in the
/// comparison `kind` (`rounding`, `status` or `mpfr`) and the rounding mode: lines
/// `NAME KIND MODE KEY=COUNT ...`. Absent keys are zero.
fn recorded(name: &str, kind: &str, mode: &str) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for line in include_str!("deviations.txt").lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 3 && fields[0] == name && fields[1] == kind && fields[2] == mode {
            for field in &fields[3..] {
                let (key, count) = field.split_once('=').expect("KEY=COUNT");
                counts.insert(key.to_string(), count.parse().unwrap());
            }
        }
    }
    counts
}

/// Fails unless the counts found (`found`: KEY and the count, every class of
/// the comparison) are the recorded ones.
fn require_recorded(name: &str, kind: &str, mode: &str, found: &[(String, usize)]) {
    let recorded = recorded(name, kind, mode);
    for key in recorded.keys() {
        assert!(
            found.iter().any(|(class, _)| class == key),
            "tests/oracle16/deviations.txt has the unknown class {key} for {name} {kind} {mode}"
        );
    }
    for (class, count) in found {
        let expected = recorded.get(class).copied().unwrap_or(0);
        assert_eq!(
            *count, expected,
            "{name} {kind} in the {mode} mode: {class}={count} where tests/oracle16/deviations.txt \
             records {expected}. A deviation of the C was found or fixed: review it, then update the file."
        );
    }
}

/// An input on which the port is not the C: its input bits, and the result and
/// flags of the port and of the C.
type Difference = (u16, (u16, u16), (u16, u16));

/// MPFR's verdict on the differences: how many the C is wrong in its result
/// and in its flags (the port being MPFR's), and the lines of those where the
/// port is not MPFR's (a failure).
fn adjudicate(
    name: &str,
    mode: &str,
    differing: &[Difference],
    with_flags: bool,
) -> (usize, usize, Vec<String>) {
    let inputs: Vec<u16> = differing.iter().map(|d| d.0).collect();
    let adjudicated = reference(name, &inputs);
    let (mut c_wrong_result, mut c_wrong_flags, mut failures) = (0, 0, Vec::new());
    let describe = |(result, flags): (u16, u16)| {
        if with_flags {
            format!("{result:#06x} {}", names(flags))
        } else {
            format!("{result:#06x}")
        }
    };
    for (n, &(x, port, c)) in differing.iter().enumerate() {
        let correct = adjudicated.as_ref().map(|all| all[n][mode_index(mode)]);
        // Without flags (the rounding comparison) only the results are held.
        let key = |(result, flags): (u16, u16)| (result, if with_flags { flags } else { 0 });
        let verdict = correct.filter(|&m| {
            let m = key(m);
            same(port.0, m.0) && key(port).1 == m.1
        });
        match verdict {
            Some(m) => {
                c_wrong_result += usize::from(!same(c.0, m.0));
                c_wrong_flags += usize::from(with_flags && c.1 != m.1);
            }
            None => failures.push(format!(
                "x={} port={} CORE-MATH={} MPFR={}",
                hex_float(x),
                describe(port),
                describe(c),
                correct.map_or("not available".to_string(), describe)
            )),
        }
    }
    (c_wrong_result, c_wrong_flags, failures)
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn show_deviations() -> usize {
    std::env::var("CORE_MATH_SHOW_DEVIATIONS")
        .ok()
        .and_then(|count| count.parse().ok())
        .unwrap_or(0)
}

/// Compares the function `name` with the rounding mode as a type (`port`, as
/// the registry of tests/support/functions16.rs builds it for the mode) with
/// the C run under `fesetround` of `mode`, on every input.
pub fn run_mode(name: &str, mode: &str, port: Port16) {
    compare_rounding(
        name,
        mode,
        port,
        &format!("oracle16-compare-rounding {name} mode={mode}"),
    );
}

/// Compares the plain function of `name` (`expf16`, `port`) with the C run to
/// nearest, printing an `oracle16-compare` line: with `expf16_with::<Nearest>` it
/// must have the same digest.
pub fn run_plain(name: &str, port: Port16) {
    compare_rounding(name, "nearest", port, &format!("oracle16-compare {name}"));
}

fn compare_rounding(name: &str, mode: &str, port: Port16, label: &str) {
    let _slot = oracle_slot();
    let oracle = environment("CORE_MATH_ORACLE16");
    let inputs = all_inputs();
    let expected = run_oracle_words(&oracle, &["evalm", mode, name], &inputs);
    assert_eq!(
        expected.len(),
        inputs.len(),
        "the oracle answered a different count"
    );
    let mut mismatches = Vec::new();
    let mut count = 0usize;
    let mut digest = FNV_OFFSET;
    let mut differing: Vec<Difference> = Vec::new();
    let Port16::One(function) = port;
    for (&x, &want) in inputs.iter().zip(&expected) {
        let got = function(f16::from_bits(x)).to_bits();
        if let Some(required) = nan_rule(x, got) {
            count += 1;
            if mismatches.len() < 10 {
                mismatches.push(format!(
                    "NAN BITS {name}: x={} port={got:#06x} the rule's={required:#06x}",
                    hex_float(x)
                ));
            }
        }
        // A NaN is equal to every NaN; digest it as one.
        let canonical = if is_nan(got) { 0x7e00 } else { got };
        digest = (digest ^ u64::from(canonical)).wrapping_mul(FNV_PRIME);
        if !same(got, want) {
            differing.push((x, (got, 0), (want, 0)));
        }
    }
    let (c_wrong_result, _, failures) = adjudicate(name, mode, &differing, false);
    count += failures.len();
    for failure in failures
        .iter()
        .take(10usize.saturating_sub(mismatches.len()))
    {
        mismatches.push(format!("MISMATCH {name} mode={mode}: {failure}"));
    }
    println!(
        "{label} hardware_fma={HARDWARE_FMA} total={} mismatches={count} c_wrong_result={c_wrong_result} digest={digest:016x}",
        inputs.len(),
    );
    assert!(
        count == 0,
        "{count} of {} results differ from CORE-MATH's:\n{}",
        inputs.len(),
        mismatches.join("\n")
    );
    require_recorded(
        name,
        "rounding",
        mode,
        &[("c_wrong_result".to_string(), c_wrong_result)],
    );
}

/// Compares `port` (the function `name` with status, in the rounding mode
/// `mode`) with the C run in that mode: the result bits (a NaN equals any NaN)
/// and the flags, on every input, printing an `oracle16-compare-status` line.
pub fn compare_status(name: &str, mode: &str, port: &StatusPort16) {
    let _slot = oracle_slot();
    let oracle = environment("CORE_MATH_ORACLE16");
    let inputs = all_inputs();
    let answers = run_oracle_words(&oracle, &["evalf", mode, name], &inputs);
    assert_eq!(
        answers.len(),
        2 * inputs.len(),
        "the oracle answered a different count"
    );
    let mut mismatches = Vec::new();
    let mut count = 0usize;
    let mut raised = [0usize; 5];
    let mut digest = FNV_OFFSET;
    let mut differing: Vec<Difference> = Vec::new();
    for (&x, pair) in inputs.iter().zip(answers.chunks(2)) {
        let (want, want_flags) = (pair[0], pair[1]);
        let (results, status) = port.call(&[f16::from_bits(x)]);
        let (got, got_flags) = (results[0].to_bits(), word(status));
        if let Some(required) = nan_rule(x, got) {
            count += 1;
            if mismatches.len() < 10 {
                mismatches.push(format!(
                    "NAN BITS {name} mode={mode}: x={} port={got:#06x} the rule's={required:#06x}",
                    hex_float(x)
                ));
            }
        }
        for (n, (_, bit, _)) in FLAG_BITS.iter().enumerate() {
            raised[n] += usize::from(want_flags & bit != 0);
        }
        let canonical = if is_nan(got) { 0x7e00 } else { got };
        for part in [canonical, got_flags] {
            digest = (digest ^ u64::from(part)).wrapping_mul(FNV_PRIME);
        }
        if !same(got, want) || got_flags != want_flags {
            differing.push((x, (got, got_flags), (want, want_flags)));
        }
    }
    let (c_wrong_result, c_wrong_flags, failures) = adjudicate(name, mode, &differing, true);
    count += failures.len();
    for failure in failures
        .iter()
        .take(10usize.saturating_sub(mismatches.len()))
    {
        mismatches.push(format!("STATUS MISMATCH {name} mode={mode}: {failure}"));
    }
    if show_deviations() > 0 {
        for (x, port_answer, c_answer) in differing.iter().take(show_deviations()) {
            println!(
                "oracle16-deviation {name} mode={mode} x={} port={:#06x} {} CORE-MATH={:#06x} {}",
                hex_float(*x),
                port_answer.0,
                names(port_answer.1),
                c_answer.0,
                names(c_answer.1)
            );
        }
    }
    println!(
        "oracle16-compare-status {name} mode={mode} hardware_fma={HARDWARE_FMA} total={} mismatches={count} c_wrong_result={c_wrong_result} c_wrong_flags={c_wrong_flags} invalid={} divide_by_zero={} overflow={} underflow={} inexact={} digest={digest:016x}",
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
    require_recorded(
        name,
        "status",
        mode,
        &[
            ("c_wrong_result".to_string(), c_wrong_result),
            ("c_wrong_flags".to_string(), c_wrong_flags),
        ],
    );
}

/// Compares both the port (`NAME_status` in the mode `mode`) and the C run in that
/// mode with MPFR, correctly rounded in that mode, on every input: result bits (a NaN
/// equals any NaN, and the port's NaN follows the rule) and the five flags. The
/// port must be MPFR's on every input; the C's differences are counted
/// (`c_wrong_result`, `c_wrong_flags`) and must be those of
/// `tests/oracle16/deviations.txt`. Prints an `oracle16-mpfr` line.
pub fn compare_mpfr(name: &str, mode: &str, port: &StatusPort16) {
    let _slot = oracle_slot();
    let oracle = environment("CORE_MATH_ORACLE16");
    let inputs = all_inputs();
    let answers = run_oracle_words(&oracle, &["evalf", mode, name], &inputs);
    let correct = reference(name, &inputs)
        .unwrap_or_else(|| panic!("no MPFR program for {name}: CORE_MATH_ADJUDICATOR is not set"));
    let column = mode_index(mode);
    let (mut port_wrong, mut c_wrong_result, mut c_wrong_flags) = (0usize, 0usize, 0usize);
    let mut mismatches = Vec::new();
    for (k, &x) in inputs.iter().enumerate() {
        let (mpfr_result, mpfr_flags) = correct[k][column];
        let (results, status) = port.call(&[f16::from_bits(x)]);
        let (got, got_flags) = (results[0].to_bits(), word(status));
        let required = nan_rule(x, got);
        if !same(got, mpfr_result) || got_flags != mpfr_flags || required.is_some() {
            port_wrong += 1;
            if mismatches.len() < 10 {
                mismatches.push(format!(
                    "x={} port={got:#06x} {} MPFR={mpfr_result:#06x} {}{}",
                    hex_float(x),
                    names(got_flags),
                    names(mpfr_flags),
                    required.map_or(String::new(), |r| format!(
                        " (the NaN rule requires {r:#06x})"
                    ))
                ));
            }
        }
        let (c_result, c_flags) = (answers[2 * k], answers[2 * k + 1]);
        c_wrong_result += usize::from(!same(c_result, mpfr_result));
        if name == "rsqrtf16" {
            // Pin both the affected inputs and the flag values. A change
            // in which 513 arguments differ must also fail.
            let expected = match x {
                0x8000 => (0, 2),          // -0, missing divide-by-zero
                0xfe00..=0xffff => (1, 0), // quiet NaNs, spurious invalid
                _ => (mpfr_flags, mpfr_flags),
            };
            assert_eq!(
                (c_flags, mpfr_flags),
                expected,
                "rsqrtf16 flags x={x:#06x} {mode}"
            );
        }
        c_wrong_flags += usize::from(c_flags != mpfr_flags);
    }
    println!(
        "oracle16-mpfr {name} mode={mode} total={} port_mismatches={port_wrong} c_wrong_result={c_wrong_result} c_wrong_flags={c_wrong_flags}",
        inputs.len()
    );
    assert!(
        port_wrong == 0,
        "{port_wrong} of {} results differ from MPFR's correctly rounded results or flags:\n{}",
        inputs.len(),
        mismatches.join("\n")
    );
    require_recorded(
        name,
        "mpfr",
        mode,
        &[
            ("c_wrong_result".to_string(), c_wrong_result),
            ("c_wrong_flags".to_string(), c_wrong_flags),
        ],
    );
}

/// The C's flags on the rows of the table of `name`, in each of the four
/// modes.
pub fn check_c_against_table(name: &str) {
    let oracle = environment("CORE_MATH_ORACLE16");
    let rows = rows(name);
    let inputs: Vec<u16> = rows.iter().map(|row| row.bits).collect();
    let mut wrong = Vec::new();
    let mut differing = 0usize;
    for (column, mode) in MODES.iter().enumerate() {
        let answers = run_oracle_words(&oracle, &["evalf", mode, name], &inputs);
        assert_eq!(answers.len(), 2 * rows.len());
        for (k, row) in rows.iter().enumerate() {
            let want = word_of_letters(row.flags[column]);
            let (result, got) = (answers[2 * k], answers[2 * k + 1]);
            // The C differs from the table in its flags, or in its result where
            // the table gives one.
            let wrong_result = row.values[column].is_some_and(|value| !same(result, value));
            let differs = got != want || wrong_result;
            let known = row.c_differs.contains(mode);
            differing += usize::from(differs);
            if differs && !known {
                wrong.push(format!(
                    "{} (x={:#06x}) in the {mode} mode: the C raised {} and returned {result:#06x}, IEEE 754 requires {} and {}",
                    row.name,
                    row.bits,
                    names(got),
                    names(want),
                    row.values[column].map_or("any result".to_string(), |v| format!("{v:#06x}"))
                ));
            } else if !differs && known {
                wrong.push(format!(
                    "{} (x={:#06x}) in the {mode} mode: the C is listed as differing from IEEE 754 (`#! c_differs`) and no longer does",
                    row.name, row.bits
                ));
            }
        }
    }
    println!(
        "oracle16-table {name} rows={} modes={} mismatches={} c_differs={differing}",
        rows.len(),
        MODES.len(),
        wrong.len()
    );
    assert!(
        wrong.is_empty(),
        "{} of {} table entries differ from IEEE 754's flags in the C:\n{}",
        wrong.len(),
        rows.len() * MODES.len(),
        wrong.join("\n")
    );
}
