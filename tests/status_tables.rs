//! The functions with exception status (tests/support/functions.rs) against
//! the tables of IEEE 754's exception flags (tests/support/NAME_status.txt,
//! written by hand and independent of the C and of the port), in all four
//! rounding modes, and the `Status` type itself.

#[macro_use]
#[path = "support/functions.rs"]
mod functions;
#[path = "support/ports.rs"]
mod ports;
#[path = "support/status_table.rs"]
mod status_table;

use core_math_rs::{Downward, Nearest, Rounding, Status, TowardZero, Upward};
use ports::{Port, StatusPort};
use status_table::{MODES, directive, rows};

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

/// The rows of the table of `name` whose flags in the mode of column `column`
/// are not the table's, with the result of the function with the rounding mode
/// checked on the way.
fn wrong_rows(name: &str, column: usize, modes: Port, status: StatusPort) -> Vec<String> {
    let mut wrong = Vec::new();
    for row in rows(name, status.arity()) {
        let arguments: Vec<f64> = row.bits.iter().map(|&bits| f64::from_bits(bits)).collect();
        let shown: Vec<String> = row
            .bits
            .iter()
            .map(|bits| format!("{bits:#018x}"))
            .collect();
        let (result, status) = match status.call(&arguments) {
            Ok(answer) => answer,
            Err(_) => {
                wrong.push(format!(
                    "{} (x={}): the function gives up",
                    row.name,
                    shown.join(",")
                ));
                continue;
            }
        };
        let got = letters(status);
        if got != row.flags[column] {
            wrong.push(format!(
                "{} (x={}): raised {got}, IEEE 754 requires {}",
                row.name,
                shown.join(","),
                row.flags[column]
            ));
        }
        // `#! value` rows give the first result of the function.
        let first = result[0];
        let nan_as_nan = |want: u64| first.is_nan() && f64::from_bits(want).is_nan();
        if let Some(want) =
            row.values[column].filter(|&want| first.to_bits() != want && !nan_as_nan(want))
        {
            wrong.push(format!(
                "{} (x={}): returned {:#018x}, IEEE 754 requires {want:#018x}",
                row.name,
                shown.join(","),
                first.to_bits()
            ));
        }
        for (result, plain) in result.iter().zip(modes.totals(&arguments)) {
            if result.to_bits() != plain.to_bits() && !(result.is_nan() && plain.is_nan()) {
                wrong.push(format!(
                    "{}: the status function's result {:#018x} is not the rounding-mode function's {:#018x}",
                    row.name,
                    result.to_bits(),
                    plain.to_bits()
                ));
            }
        }
    }
    wrong
}

fn check_table(name: &str, column: usize, modes: Port, status: StatusPort) {
    let arity = status.arity();
    let wrong = wrong_rows(name, column, modes, status);
    assert!(
        wrong.is_empty(),
        "{} of {} table entries differ from IEEE 754's flags in the {} mode:\n{}",
        wrong.len(),
        rows(name, arity).len(),
        MODES[column],
        wrong.join("\n")
    );
}

/// One test of a function: the table in the mode of column `$column`.
macro_rules! table_test {
    ($name:ident, $ports:ident, $test:ident, $column:literal, $marker:ident) => {
        #[test]
        fn $test() {
            let (modes, status) = $ports::<$marker>();
            check_table(stringify!($name), $column, modes, status);
        }
    };
}

macro_rules! table_tests {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {$(
        mod $name {
            use super::*;

            fn ports<R: Rounding>() -> (Port, StatusPort) {
                (
                    Port::$mc($(core_math_rs::$mf::<R>),+),
                    StatusPort::$sc($(core_math_rs::$sf::<R>),+),
                )
            }
            table_test!($name, ports, matches_the_table_in_nearest_mode, 0, Nearest);
            table_test!($name, ports, matches_the_table_in_upward_mode, 1, Upward);
            table_test!($name, ports, matches_the_table_in_downward_mode, 2, Downward);
            table_test!($name, ports, matches_the_table_in_toward_zero_mode, 3, TowardZero);

            /// The table shows what its directives say it does: every flag the
            /// function reaches (and the empty status) appears in a row, no
            /// flag it never raises does, and the table is not short.
            #[test]
            fn the_table_is_not_trivial() {
                let name = stringify!($name);
                let arity = StatusPort::$sc($(core_math_rs::$sf::<core_math_rs::Nearest>),+).arity();
                let rows = rows(name, arity);
                let table: Vec<&str> = rows.iter().flat_map(|row| row.flags).collect();
                let reaches = directive(name, "reaches");
                assert!(!reaches.is_empty(), "{name}_status.txt has no `#! reaches` directive");
                for letter in std::iter::once("-").chain(reaches.iter().copied()) {
                    assert!(
                        table.iter().any(|flags| flags.contains(letter)),
                        "no row of the table has {letter}"
                    );
                }
                for letter in directive(name, "never") {
                    assert!(
                        !table.iter().any(|flags| flags.contains(letter)),
                        "a row of the table has {letter}, which the function never raises"
                    );
                }
                let least: usize = directive(name, "min_rows")[0].parse().unwrap();
                assert!(rows.len() >= least, "the table is short: {} rows", rows.len());
            }
        }
    )*};
}

for_each_function!(table_tests);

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
