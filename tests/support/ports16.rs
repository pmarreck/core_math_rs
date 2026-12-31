//! The shapes of the binary16 ports under test, shared by the oracle's
//! comparisons and the tests of the tables of exception flags. The shapes of
//! functions of two arguments (`atan2f16`, `powf16`, `hypotf16`, `compoundf16`)
//! are added here when they are ported. Needs the `f16` feature (the
//! including crate says `#![feature(f16)]`).
#![allow(dead_code)]

use core_math_rs::Status;

/// The port under test.
#[derive(Clone, Copy)]
pub enum Port16 {
    One(fn(f16) -> f16),
}

impl Port16 {
    /// The number of arguments: each input is this many bit patterns.
    pub fn arity(&self) -> usize {
        match self {
            Port16::One(_) => 1,
        }
    }

    /// The results on the arguments.
    pub fn totals(&self, arguments: &[f16]) -> Vec<f16> {
        match self {
            Port16::One(port) => vec![port(arguments[0])],
        }
    }
}

/// A function that returns its result with its exception flags.
#[derive(Clone, Copy)]
pub enum StatusPort16 {
    One(fn(f16) -> (f16, Status)),
}

impl StatusPort16 {
    /// The number of arguments.
    pub fn arity(&self) -> usize {
        match self {
            StatusPort16::One(_) => 1,
        }
    }

    /// The results and flags on the arguments.
    pub fn call(&self, arguments: &[f16]) -> (Vec<f16>, Status) {
        match self {
            StatusPort16::One(port) => {
                let (result, status) = port(arguments[0]);
                (vec![result], status)
            }
        }
    }
}
