//! The comparison of each binary32 port with the C, bit for bit, in each
//! rounding mode (`NAME_with` against the C run under `fesetround`, `oracle32
//! evalm`), and of `NAME_status` with the result and the flags the C raises
//! (`oracle32 evalf`), and of the C with the table of IEEE 754's flags.
//! Where the port and the C differ, MPFR decides (tests/mpfr/univariate32.c,
//! run through `CORE_MATH_ADJUDICATOR_NAME`): the difference is accepted only
//! if the port is MPFR's and the C is not, and then it is counted
//! (`c_wrong_result`, `c_wrong_flags`) and must be what
//! `tests/oracle32/deviations.txt` records.

use super::cases::case_named;
use super::inputs::Inputs;
use super::run::{
    describe_arguments, distinct_inputs, environment, is_nan, nan_rule, oracle_slot,
    run_oracle_words, same,
};
use super::{Port32, StatusPort32};
use core_math_rs::{HARDWARE_FMA, Status};
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

#[path = "../support/status_table32.rs"]
mod status_table32;
use status_table32::{MODES, rows};

/// The flags in the encoding of oracle32.c: one bit each, in IEEE 754's order.
const FLAG_BITS: [(Status, u32, &str); 5] = [
    (Status::INVALID, 1, "invalid"),
    (Status::DIVIDE_BY_ZERO, 2, "divide_by_zero"),
    (Status::OVERFLOW, 4, "overflow"),
    (Status::UNDERFLOW, 8, "underflow"),
    (Status::INEXACT, 16, "inexact"),
];

fn word(status: Status) -> u32 {
    FLAG_BITS
        .iter()
        .filter(|(flag, _, _)| status.contains(*flag))
        .fold(0, |word, (_, bit, _)| word | bit)
}

/// The names of the flags in an oracle word, like `overflow|inexact` (`none`
/// for no flag).
fn names(word: u32) -> String {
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
fn word_of_letters(letters: &str) -> u32 {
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

/// What MPFR says for each of the `inputs` (`arity` words each): the result bits and the flags in
/// each of the four modes, or none where check.sh built no program.
fn reference(name: &str, inputs: &[u32], arity: usize) -> Option<Vec<[(u32, u32); 4]>> {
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
    let lines: Vec<String> = inputs
        .chunks(arity)
        .map(|bits| {
            let words: Vec<String> = bits.iter().map(|word| format!("{word:08x}")).collect();
            format!("{}\n", words.join(" "))
        })
        .collect();
    let writer = std::thread::spawn(move || {
        for line in lines {
            stdin.write_all(line.as_bytes()).unwrap();
        }
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success(), "the MPFR program of {name} failed");
    let text = String::from_utf8(output.stdout).unwrap();
    let answers: Vec<[(u32, u32); 4]> = text
        .lines()
        .map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(fields.len(), arity + 8, "the MPFR program wrote {line}");
            let mut answer = [(0, 0); 4];
            for (mode, slot) in answer.iter_mut().enumerate() {
                *slot = (
                    u32::from_str_radix(fields[arity + 2 * mode], 16).unwrap(),
                    fields[arity + 1 + 2 * mode].parse().unwrap(),
                );
            }
            answer
        })
        .collect();
    assert_eq!(
        answers.len(),
        inputs.len() / arity,
        "the MPFR program answered a different count"
    );
    Some(answers)
}

/// The counts that `tests/oracle32/deviations.txt` records for `name`, in the
/// comparison `kind` (`rounding` or `status`) and the rounding mode: lines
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
            "tests/oracle32/deviations.txt has the unknown class {key} for {name} {kind} {mode}"
        );
    }
    for (class, count) in found {
        let expected = recorded.get(class).copied().unwrap_or(0);
        assert_eq!(
            *count, expected,
            "{name} {kind} in the {mode} mode: {class}={count} where tests/oracle32/deviations.txt \
             records {expected}. A deviation of the C was found or fixed: review it, then update the file."
        );
    }
}

/// An input on which the port is not the C: its input bits (one word for each argument), and
/// the result and flags of the port and of the C.
type Difference = (Vec<u32>, (u32, u32), (u32, u32));

/// MPFR's verdict on the differences: how many the C is wrong in its result
/// and in its flags (the port being MPFR's), and the lines of those where the
/// port is not MPFR's (a failure).
fn adjudicate(
    name: &str,
    mode: &str,
    differing: &[Difference],
    with_flags: bool,
) -> (usize, usize, Vec<String>) {
    let inputs: Vec<u32> = differing.iter().flat_map(|d| d.0.clone()).collect();
    let adjudicated = reference(name, &inputs, case_named(name).port.arity());
    let (mut c_wrong_result, mut c_wrong_flags, mut failures) = (0, 0, Vec::new());
    let describe = |(result, flags): (u32, u32)| {
        if with_flags {
            format!("{result:#010x} {}", names(flags))
        } else {
            format!("{result:#010x}")
        }
    };
    for (n, (x, port, c)) in differing.iter().enumerate() {
        let (port, c) = (*port, *c);
        let correct = adjudicated.as_ref().map(|all| all[n][mode_index(mode)]);
        // Without flags (the rounding comparison) only the results are held.
        let key = |(result, flags): (u32, u32)| (result, if with_flags { flags } else { 0 });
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
                "{} port={} CORE-MATH={} MPFR={}",
                describe_arguments(x),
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
/// the registry of tests/support/functions32.rs builds it for the mode) with
/// the C run under `fesetround` of `mode`, on the inputs of its case.
pub fn run_mode(name: &str, mode: &str, port: Port32) {
    compare_rounding(
        name,
        mode,
        port,
        &format!("oracle32-compare-rounding {name} mode={mode}"),
    );
}

/// Compares the plain function of `name` (`expf`, the port of the case) with the C run to nearest,
/// printing an `oracle32-compare` line: with `expf_with::<Nearest>` it must have the same digest.
pub fn run_plain(name: &str) {
    compare_rounding(
        name,
        "nearest",
        case_named(name).port,
        &format!("oracle32-compare {name}"),
    );
}

fn compare_rounding(name: &str, mode: &str, port: Port32, label: &str) {
    let _slot = oracle_slot();
    let case = case_named(name);
    let oracle = environment("CORE_MATH_ORACLE32");
    let Inputs {
        all: inputs,
        arity,
        worst,
        special,
        random,
    } = Inputs::build(case);
    let expected = run_oracle_words(&oracle, &["evalm", mode, name], &inputs);
    assert_eq!(
        expected.len(),
        inputs.len() / arity,
        "the oracle answered a different count"
    );
    let mut mismatches = Vec::new();
    let mut count = 0usize;
    let mut digest = FNV_OFFSET;
    let mut differing: Vec<Difference> = Vec::new();
    for (x, &want) in inputs.chunks(arity).zip(&expected) {
        let got = port.call_bits(x);
        if let Some(required) = nan_rule(x, got) {
            count += 1;
            if mismatches.len() < 10 {
                mismatches.push(format!(
                    "NAN BITS {name}: {} port={got:#010x} the rule's={required:#010x}",
                    describe_arguments(x)
                ));
            }
        }
        // A NaN is equal to every NaN; digest it as one.
        let canonical = if is_nan(got) { 0x7fc0_0000 } else { got };
        digest = (digest ^ u64::from(canonical)).wrapping_mul(FNV_PRIME);
        if !same(got, want) {
            differing.push((x.to_vec(), (got, 0), (want, 0)));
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
        "{label} hardware_fma={HARDWARE_FMA} worst={worst} special={special} random={random} total={} distinct={} mismatches={count} c_wrong_result={c_wrong_result} digest={digest:016x}",
        inputs.len() / arity,
        distinct_inputs(&inputs, arity),
    );
    assert!(
        count == 0,
        "{count} of {} results differ from CORE-MATH's:\n{}",
        inputs.len() / arity,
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
/// and the flags, on every input of the case, printing an
/// `oracle32-compare-status` line.
pub fn compare_status(name: &str, mode: &str, port: &StatusPort32) {
    let _slot = oracle_slot();
    let case = case_named(name);
    let oracle = environment("CORE_MATH_ORACLE32");
    let Inputs {
        all: inputs,
        arity,
        worst,
        special,
        random,
    } = Inputs::build(case);
    let answers = run_oracle_words(&oracle, &["evalf", mode, name], &inputs);
    assert_eq!(
        answers.len(),
        2 * (inputs.len() / arity),
        "the oracle answered a different count"
    );
    let mut mismatches = Vec::new();
    let mut count = 0usize;
    let mut raised = [0usize; 5];
    let mut digest = FNV_OFFSET;
    let mut differing: Vec<Difference> = Vec::new();
    for (x, pair) in inputs.chunks(arity).zip(answers.chunks(2)) {
        let (want, want_flags) = (pair[0], pair[1]);
        let (got, status) = port.call_bits(x);
        let got_flags = word(status);
        if let Some(required) = nan_rule(x, got) {
            count += 1;
            if mismatches.len() < 10 {
                mismatches.push(format!(
                    "NAN BITS {name} mode={mode}: {} port={got:#010x} the rule's={required:#010x}",
                    describe_arguments(x)
                ));
            }
        }
        for (n, (_, bit, _)) in FLAG_BITS.iter().enumerate() {
            raised[n] += usize::from(want_flags & bit != 0);
        }
        let canonical = if is_nan(got) { 0x7fc0_0000 } else { got };
        for part in [canonical, got_flags] {
            digest = (digest ^ u64::from(part)).wrapping_mul(FNV_PRIME);
        }
        if !same(got, want) || got_flags != want_flags {
            differing.push((x.to_vec(), (got, got_flags), (want, want_flags)));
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
                "oracle32-deviation {name} mode={mode} {} port={:#010x} {} CORE-MATH={:#010x} {}",
                describe_arguments(x),
                port_answer.0,
                names(port_answer.1),
                c_answer.0,
                names(c_answer.1)
            );
        }
    }
    println!(
        "oracle32-compare-status {name} mode={mode} hardware_fma={HARDWARE_FMA} worst={worst} special={special} random={random} total={} distinct={} mismatches={count} c_wrong_result={c_wrong_result} c_wrong_flags={c_wrong_flags} invalid={} divide_by_zero={} overflow={} underflow={} inexact={} digest={digest:016x}",
        inputs.len() / arity,
        distinct_inputs(&inputs, arity),
        raised[0],
        raised[1],
        raised[2],
        raised[3],
        raised[4],
    );
    assert!(
        count == 0,
        "{count} of {} results differ from CORE-MATH's (result bits or exception flags):\n{}",
        inputs.len() / arity,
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

/// The C's flags on the rows of the table of `name`, in each of the four
/// modes.
pub fn check_c_against_table(name: &str) {
    let oracle = environment("CORE_MATH_ORACLE32");
    let arity = case_named(name).port.arity();
    let rows = rows(name, arity);
    let inputs: Vec<u32> = rows.iter().flat_map(|row| row.bits.clone()).collect();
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
            // The small-addend cases lose only inexact. The root
            // cases must still produce the exit sentinel.
            const BAILED: u32 = 0x7fa0_dead; // tests/oracle32/oracle32.c
            if name == "compoundf" && known && row.name.starts_with("small-addend-") {
                if row.values[column] != Some(result) || got != 0 || want != 16 {
                    wrong.push(format!(
                        "{} in the {mode} mode: expected only missing inexact, got {result:#010x} with flags {got}",
                        row.name
                    ));
                }
            } else if name == "compoundf" && known && (result, got) != (BAILED, 0) {
                wrong.push(format!(
                    "{} in the {mode} mode: expected a C exit, got {result:#010x} with flags {got}",
                    row.name
                ));
            } else if differs && !known {
                wrong.push(format!(
                    "{} ({}) in the {mode} mode: the C raised {} and returned {result:#010x}, IEEE 754 requires {} and {}",
                    row.name,
                    describe_arguments(&row.bits),
                    names(got),
                    names(want),
                    row.values[column].map_or("any result".to_string(), |v| format!("{v:#010x}"))
                ));
            } else if !differs && known {
                wrong.push(format!(
                    "{} ({}) in the {mode} mode: the C is listed as differing from IEEE 754 (`#! c_differs`) and no longer does",
                    row.name,
                    describe_arguments(&row.bits)
                ));
            }
        }
    }
    println!(
        "oracle32-table {name} rows={} modes={} mismatches={} c_differs={differing}",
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

/// MPFR's flags (and the results the table gives) on the rows of the table of `name`, in each of
/// the four modes: the table is written by hand from IEEE 754, and the independent MPFR program
/// (tests/mpfr, the adjudicator) must agree with it on every row.
pub fn check_mpfr_against_table(name: &str) {
    let arity = case_named(name).port.arity();
    let rows = rows(name, arity);
    let inputs: Vec<u32> = rows.iter().flat_map(|row| row.bits.clone()).collect();
    let answers = reference(name, &inputs, arity)
        .unwrap_or_else(|| panic!("check.sh built no MPFR program for {name}"));
    let mut wrong = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        for (column, mode) in MODES.iter().enumerate() {
            let (result, flags) = answers[k][column];
            let want = word_of_letters(row.flags[column]);
            let wrong_result = row.values[column].is_some_and(|value| !same(result, value));
            if flags != want || wrong_result {
                wrong.push(format!(
                    "{} ({}) in the {mode} mode: MPFR gives {} and {result:#010x}, the table has {}",
                    row.name,
                    describe_arguments(&row.bits),
                    names(flags),
                    names(want)
                ));
            }
        }
    }
    println!(
        "oracle32-table-mpfr {name} rows={} modes={} mismatches={}",
        rows.len(),
        MODES.len(),
        wrong.len()
    );
    assert!(
        wrong.is_empty(),
        "{} table entries differ from MPFR's flags:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
