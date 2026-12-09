//! `exp_status` against the table of IEEE 754's exception flags
//! (tests/support/exp_status.txt, written by hand and independent of the C and
//! of the port), in all four rounding modes, and the `Status` type itself.

#[path = "support/status_table.rs"]
mod status_table;

use core_math_rs::{Downward, Nearest, Rounding, Status, TowardZero, Upward, exp_status, exp_with};
use status_table::{MODES, rows};

/// The letters of the table for a status: I, Z, O, U, X in that order, or "-".
fn letters(status: Status) -> String {
    let all = [
        ('I', Status::INVALID),
        ('Z', Status::DIVIDE_BY_ZERO),
        ('O', Status::OVERFLOW),
        ('U', Status::UNDERFLOW),
        ('X', Status::INEXACT),
    ];
    let text: String = all
        .iter()
        .filter(|(_, flag)| status.contains(*flag))
        .map(|(letter, _)| *letter)
        .collect();
    if text.is_empty() {
        "-".to_string()
    } else {
        text
    }
}

/// The rows whose flags in the mode `R` (column `column`) are not the table's,
/// with the result of the mode-generic function checked on the way.
fn wrong_rows<R: Rounding>(column: usize) -> Vec<String> {
    let mut wrong = Vec::new();
    for row in rows() {
        let x = f64::from_bits(row.bits);
        let (result, status) = exp_status::<R>(x);
        let got = letters(status);
        if got != row.flags[column] {
            wrong.push(format!(
                "{} (x={:#018x}): raised {got}, IEEE 754 requires {}",
                row.name, row.bits, row.flags[column]
            ));
        }
        let plain = exp_with::<R>(x);
        if result.to_bits() != plain.to_bits() && !(result.is_nan() && plain.is_nan()) {
            wrong.push(format!(
                "{}: exp_status result {:#018x} is not exp_with's {:#018x}",
                row.name,
                result.to_bits(),
                plain.to_bits()
            ));
        }
    }
    wrong
}

fn check_table<R: Rounding>(mode: usize) {
    let wrong = wrong_rows::<R>(mode);
    assert!(
        wrong.is_empty(),
        "{} of {} table entries differ from IEEE 754's flags in the {} mode:\n{}",
        wrong.len(),
        rows().len(),
        MODES[mode],
        wrong.join("\n")
    );
}

#[test]
fn exp_status_matches_the_table_in_nearest_mode() {
    check_table::<Nearest>(0);
}

#[test]
fn exp_status_matches_the_table_in_upward_mode() {
    check_table::<Upward>(1);
}

#[test]
fn exp_status_matches_the_table_in_downward_mode() {
    check_table::<Downward>(2);
}

#[test]
fn exp_status_matches_the_table_in_toward_zero_mode() {
    check_table::<TowardZero>(3);
}

#[test]
fn the_table_is_not_trivial() {
    // Every flag exp can raise, and the empty status, appears in it.
    let table: Vec<String> = rows()
        .iter()
        .flat_map(|row| row.flags)
        .map(String::from)
        .collect();
    for letter in ["-", "I", "O", "U", "X"] {
        assert!(
            table.iter().any(|flags| flags.contains(letter)),
            "no row of the table has {letter}"
        );
    }
    assert!(
        rows().len() >= 30,
        "the table is short: {} rows",
        rows().len()
    );
}

#[test]
fn a_status_is_a_set_of_the_five_flags() {
    assert!(Status::NONE.is_empty());
    assert_eq!(Status::default(), Status::NONE);
    let flags = [
        Status::INVALID,
        Status::DIVIDE_BY_ZERO,
        Status::OVERFLOW,
        Status::UNDERFLOW,
        Status::INEXACT,
    ];
    for (i, a) in flags.into_iter().enumerate() {
        assert!(!a.is_empty());
        assert!(a.contains(a));
        assert!(!Status::NONE.contains(a));
        for (j, b) in flags.into_iter().enumerate() {
            // The flags are five distinct bits.
            assert_eq!(a.contains(b), i == j, "flag {i} against flag {j}");
        }
    }
    // Accumulating, as the sticky hardware flags do.
    let mut sticky = Status::NONE;
    sticky |= Status::INEXACT;
    sticky |= Status::INEXACT | Status::OVERFLOW;
    assert_eq!(sticky, Status::OVERFLOW | Status::INEXACT);
    assert!(sticky.contains(Status::OVERFLOW));
    assert!(sticky.contains(Status::OVERFLOW | Status::INEXACT));
    assert!(!sticky.contains(Status::OVERFLOW | Status::UNDERFLOW));
    assert!(!sticky.contains(Status::UNDERFLOW));
    // The empty status is contained in every status.
    assert!(sticky.contains(Status::NONE));
}

#[test]
fn a_status_debug_names_its_flags() {
    assert_eq!(format!("{:?}", Status::NONE), "Status(NONE)");
    assert_eq!(format!("{:?}", Status::INVALID), "Status(INVALID)");
    assert_eq!(
        format!("{:?}", Status::OVERFLOW | Status::INEXACT),
        "Status(OVERFLOW | INEXACT)"
    );
    assert_eq!(
        format!(
            "{:?}",
            Status::INVALID
                | Status::DIVIDE_BY_ZERO
                | Status::OVERFLOW
                | Status::UNDERFLOW
                | Status::INEXACT
        ),
        "Status(INVALID | DIVIDE_BY_ZERO | OVERFLOW | UNDERFLOW | INEXACT)"
    );
}
