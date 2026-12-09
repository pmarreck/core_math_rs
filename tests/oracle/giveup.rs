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

/// MPFR's atan2 in round-to-nearest, as bits, for each input on which the C
/// gave up (`expected` is `BAILED`), by the index of the input.
pub fn mpfr_nearest(inputs: &[u64], expected: &[u64]) -> HashMap<usize, u64> {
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
