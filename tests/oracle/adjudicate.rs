//! Where the port and CORE-MATH's C differ, MPFR decides which is right.
//!
//! The port is meant to return the correctly rounded result and IEEE 754's
//! exception flags, which CORE-MATH's C does not do in every case (it is wrong
//! on a few inputs, which the tests count and the report to its authors
//! lists). A mismatch with the C is therefore accepted only when
//!
//! - the test-only MPFR program of the function (`tests/mpfr/NAME.c`, run
//!   through the `CORE_MATH_ADJUDICATOR_NAME` variable of check.sh) gives, in that
//!   rounding mode, the result and the flags the port returned, and
//! - the C's result or flags are not MPFR's: the C is wrong there.
//!
//! Every other mismatch (the port differs from MPFR, whatever the C does) is
//! a failure. The accepted ones are counted by class, `c_wrong_result` (the C's
//! result is not the correctly rounded one) and `c_wrong_flags` (its flags are
//! not IEEE 754's), printed on the line of the comparison, and must equal the
//! numbers of `tests/oracle/deviations.txt`: a new deviation, or one the C's
//! authors fix, changes a count and fails the check until the file is
//! reviewed. MPFR is consulted only for the inputs that differ.
//!
//! The program reads lines of the argument bits in hexadecimal and writes, for
//! each, the arguments again and then, for the modes nearest, upward, downward
//! and toward zero, the result bits (hexadecimal) and the flags (decimal, in
//! the encoding of oracle.c).

use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

/// What MPFR says for one input: the result bits and the flags in each of the
/// four rounding modes, in the order nearest, upward, downward, toward zero.
pub type Reference = [(u64, u64); 4];

/// The index of a rounding mode (by the oracle's name) in a `Reference`.
pub fn mode_index(mode: &str) -> usize {
    ["nearest", "upward", "downward", "towardzero"]
        .iter()
        .position(|&name| name == mode)
        .unwrap_or_else(|| panic!("unknown rounding mode {mode}"))
}

/// The MPFR program of `name`, if check.sh built one (`CORE_MATH_ADJUDICATOR_NAME`).
fn program(name: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(format!("CORE_MATH_ADJUDICATOR_{}", name.to_uppercase()))
}

/// MPFR's result and flags for each of the `arguments` (the bits of one input
/// each), or none where the function has no program.
pub fn reference(name: &str, arguments: &[Vec<u64>]) -> Option<Vec<Reference>> {
    if arguments.is_empty() {
        return Some(Vec::new());
    }
    let program = program(name)?;
    let mut child = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    // The program answers while this writes: a thread feeds it, so that
    // neither side fills a pipe and waits for the other.
    let lines: Vec<String> = arguments
        .iter()
        .map(|bits| {
            bits.iter()
                .map(|word| format!("{word:016x}"))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    let writer = std::thread::spawn(move || {
        for line in lines {
            writeln!(stdin, "{line}").unwrap();
        }
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success(), "the MPFR program of {name} failed");
    let text = String::from_utf8(output.stdout).unwrap();
    let arity = arguments[0].len();
    let answers: Vec<Reference> = text
        .lines()
        .map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(fields.len(), arity + 8, "the MPFR program wrote {line}");
            let mut reference = [(0, 0); 4];
            for (mode, slot) in reference.iter_mut().enumerate() {
                let at = arity + 2 * mode;
                *slot = (
                    u64::from_str_radix(fields[at], 16).unwrap(),
                    fields[at + 1].parse().unwrap(),
                );
            }
            reference
        })
        .collect();
    assert_eq!(
        answers.len(),
        arguments.len(),
        "the MPFR program answered a different count"
    );
    Some(answers)
}

/// The counts that `tests/oracle/deviations.txt` records for `name`, in the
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
pub fn require_recorded(name: &str, kind: &str, mode: &str, found: &[(String, usize)]) {
    let recorded = recorded(name, kind, mode);
    for key in recorded.keys() {
        assert!(
            found.iter().any(|(class, _)| class == key),
            "tests/oracle/deviations.txt has the unknown class {key} for {name} {kind} {mode}"
        );
    }
    for (class, count) in found {
        let expected = recorded.get(class).copied().unwrap_or(0);
        assert_eq!(
            *count, expected,
            "{name} {kind} in the {mode} mode: {class}={count} where tests/oracle/deviations.txt \
             records {expected}. A deviation of the C was found or fixed: review it \
             (docs/plan_context/{name}-upstream-report.md), then update the file."
        );
    }
}

/// MPFR's verdict on an input where the port and the C differ.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The port is right (MPFR's result and flags) and the C is wrong in its
    /// result, its flags, or both.
    CIsWrong { result: bool, flags: bool },
    /// Anything else: the port differs from MPFR (whatever the C does), or
    /// MPFR is not available.
    Unconfirmed,
}

/// Judges `port` and `c` (each a result and flags; a comparison without flags
/// gives zero for both) against `mpfr` (none where there is no program).
pub fn judge(port: (u64, u64), c: (u64, u64), mpfr: Option<(u64, u64)>) -> Verdict {
    let Some(correct) = mpfr else {
        return Verdict::Unconfirmed;
    };
    if !super::run::same(port.0, correct.0) || port.1 != correct.1 {
        return Verdict::Unconfirmed;
    }
    let result = !super::run::same(c.0, correct.0);
    let flags = c.1 != correct.1;
    if result || flags {
        Verdict::CIsWrong { result, flags }
    } else {
        Verdict::Unconfirmed
    }
}

#[cfg(test)]
mod tests {
    use super::{Verdict, judge};

    const NAN: u64 = 0x7ff8_0000_0000_0000;

    #[test]
    fn the_port_agreeing_with_mpfr_against_the_c_is_a_wrong_c() {
        assert_eq!(
            judge((1, 4), (2, 4), Some((1, 4))),
            Verdict::CIsWrong {
                result: true,
                flags: false
            }
        );
        assert_eq!(
            judge((1, 4), (1, 20), Some((1, 4))),
            Verdict::CIsWrong {
                result: false,
                flags: true
            }
        );
        assert_eq!(
            judge((1, 4), (2, 20), Some((1, 4))),
            Verdict::CIsWrong {
                result: true,
                flags: true
            }
        );
    }

    #[test]
    fn an_input_where_all_three_agree_is_not_a_deviation() {
        assert_eq!(judge((1, 4), (1, 4), Some((1, 4))), Verdict::Unconfirmed);
    }

    #[test]
    fn a_nan_is_any_nan() {
        assert_eq!(
            judge((NAN, 1), (NAN, 0), Some((NAN | 5, 1))),
            Verdict::CIsWrong {
                result: false,
                flags: true
            }
        );
    }

    #[test]
    fn a_port_that_disagrees_with_mpfr_is_never_accepted() {
        // The C agrees with MPFR: the port is wrong.
        assert_eq!(judge((2, 4), (1, 4), Some((1, 4))), Verdict::Unconfirmed);
        // The C and the port are both wrong, in result or in flags.
        assert_eq!(judge((2, 4), (3, 4), Some((1, 4))), Verdict::Unconfirmed);
        assert_eq!(judge((1, 20), (1, 4), Some((1, 4))), Verdict::Unconfirmed);
        assert_eq!(judge((1, 20), (1, 8), Some((1, 4))), Verdict::Unconfirmed);
    }

    #[test]
    fn without_mpfr_nothing_is_confirmed() {
        assert_eq!(judge((1, 4), (2, 4), None), Verdict::Unconfirmed);
    }
}
