#![feature(f16)]
#![allow(dead_code, unused_imports, unused_macros)] // the registry is empty until the first function lands
//! The binary16 functions with exception status (tests/support/functions16.rs)
//! against the tables of IEEE 754's exception flags
//! (tests/support/binary16/NAME_status.txt, written by hand and independent of
//! the C and of the port), in all four rounding modes: the binary16 counterpart
//! of tests/status_tables.rs.

#[macro_use]
#[path = "support/functions16.rs"]
mod functions;
#[path = "support/ports16.rs"]
mod ports;
#[path = "support/status_table16.rs"]
mod status_table16;

use core_math_rs::{Downward, Nearest, Rounding, Status, TowardZero, Upward};
use ports::{Port16, StatusPort16};
use status_table16::{MODES, directive, rows};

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
fn wrong_rows(name: &str, column: usize, modes: Port16, status: StatusPort16) -> Vec<String> {
    let mut wrong = Vec::new();
    for row in rows(name) {
        let argument = f16::from_bits(row.bits);
        let (result, status) = status.call(&[argument]);
        let got = letters(status);
        if got != row.flags[column] {
            wrong.push(format!(
                "{} (x={:#06x}): raised {got}, IEEE 754 requires {}",
                row.name, row.bits, row.flags[column]
            ));
        }
        // `#! value` rows give the result of the function.
        let first = result[0];
        let nan_as_nan = |want: u16| first.is_nan() && f16::from_bits(want).is_nan();
        if let Some(want) =
            row.values[column].filter(|&want| first.to_bits() != want && !nan_as_nan(want))
        {
            wrong.push(format!(
                "{} (x={:#06x}): returned {:#06x}, IEEE 754 requires {want:#010x}",
                row.name,
                row.bits,
                first.to_bits()
            ));
        }
        for (result, plain) in result.iter().zip(modes.totals(&[argument])) {
            if result.to_bits() != plain.to_bits() && !(result.is_nan() && plain.is_nan()) {
                wrong.push(format!(
                    "{}: the status function's result {:#06x} is not the rounding-mode function's {:#06x}",
                    row.name,
                    result.to_bits(),
                    plain.to_bits()
                ));
            }
        }
    }
    wrong
}

fn check_table(name: &str, column: usize, modes: Port16, status: StatusPort16) {
    let wrong = wrong_rows(name, column, modes, status);
    assert!(
        wrong.is_empty(),
        "{} of {} table entries differ from IEEE 754's flags in the {} mode:\n{}",
        wrong.len(),
        rows(name).len(),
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
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
      /// The tests are in a module of their own, so that their names (`tables16::expf16::...`) are
      /// not those of the binary64 tests of tests/status_tables.rs.
      mod tables16 {$(
        pub mod $name {
            use crate::*;

            fn ports<R: Rounding>() -> (Port16, StatusPort16) {
                (
                    Port16::$mc($(core_math_rs::$mf::<R>),+),
                    StatusPort16::$sc($(core_math_rs::$sf::<R>),+),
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
                let rows = rows(name);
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
      )*}
    };
}

for_each_function16!(table_tests);
