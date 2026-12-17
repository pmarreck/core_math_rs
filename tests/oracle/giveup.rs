//! The inputs on which the C gives up (atan2's own worst cases), held to
//! MPFR's correctly rounded result, and the continuing C that finishes the
//! conversion it gave up on.

use super::run::BAILED;
use super::run::environment;
use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};

/// Whether tests/oracle/functions.txt marks the function `continues`: its C,
/// built with an `exit` that returns (tests/oracle/continue.h), finishes the
/// conversion it gave up on, and the check builds it into the oracle of
/// `CORE_MATH_CONTINUE_ORACLE`. The port's approximations must then be that
/// C's results.
pub fn continues(name: &str) -> bool {
    include_str!("functions.txt").lines().any(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        fields.first() == Some(&name) && fields.get(2) == Some(&"continues")
    })
}

/// The functions whose give-up inputs the port answers, held to MPFR's
/// correctly rounded result (the `CORE_MATH_MPFR_ATAN2` program).
pub fn mpfr_reference(name: &str) -> bool {
    name == "atan2"
}

/// MPFR's atan2 in the rounding mode of the column (`mode_index` of the mode:
/// nearest, upward, downward, toward zero), as bits, for each input on which
/// the C gave up (`expected` is `BAILED`), by the index of the input.
pub fn mpfr_results(inputs: &[u64], expected: &[u64], column: usize) -> HashMap<usize, u64> {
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
    let results: Vec<u64> = text
        .lines()
        .map(|line| {
            u64::from_str_radix(line.split_whitespace().nth(2 + 2 * column).unwrap(), 16).unwrap()
        })
        .collect();
    assert_eq!(
        results.len(),
        bailed.len(),
        "the MPFR program answered a different count"
    );
    bailed.into_iter().zip(results).collect()
}

/// The columns of the MPFR program are the modes: nearest, upward, downward,
/// toward zero. The pair of atan2.wc below has four distinct results, one of
/// its table of known inputs (src/atan2/known.rs), and none of the oracle's
/// inputs is one the C gives up on, so this is what reads the column.
#[test]
fn mpfr_results_are_read_from_the_mode_column() {
    let inputs = [0x3cc8_0000_0000_0003u64, 0x3ff0_0000_0000_0003];
    let expected = [BAILED];
    // nearest, upward, downward, toward zero
    let results = [
        0x3cc7_ffff_ffff_ffffu64,
        0x3cc7_ffff_ffff_ffff,
        0x3cc7_ffff_ffff_fffe,
        0x3cc7_ffff_ffff_fffe,
    ];
    for (column, &want) in results.iter().enumerate() {
        let got = mpfr_results(&inputs, &expected, column);
        assert_eq!(got.get(&0), Some(&want), "column {column}");
    }
}
