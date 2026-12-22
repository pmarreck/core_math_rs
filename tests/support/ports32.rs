//! The shapes of the binary32 ports under test, shared by the oracle's
//! comparisons, the tests of the tables of exception flags and the exhaustive
//! campaign. The shapes of functions of two arguments (`atan2f`, `powf`,
//! `hypotf`, `compoundf`) are added here when they are ported.
#![allow(dead_code)]

use core_math_rs::Status;

/// The port under test.
#[derive(Clone, Copy)]
pub enum Port32 {
    One(fn(f32) -> f32),
}

impl Port32 {
    /// The number of arguments: each input is this many bit patterns.
    pub fn arity(&self) -> usize {
        match self {
            Port32::One(_) => 1,
        }
    }

    /// The results on the arguments.
    pub fn totals(&self, arguments: &[f32]) -> Vec<f32> {
        match self {
            Port32::One(port) => vec![port(arguments[0])],
        }
    }
}

/// A function that returns its result with its exception flags.
#[derive(Clone, Copy)]
pub enum StatusPort32 {
    One(fn(f32) -> (f32, Status)),
}

impl StatusPort32 {
    /// The number of arguments.
    pub fn arity(&self) -> usize {
        match self {
            StatusPort32::One(_) => 1,
        }
    }

    /// The results and flags on the arguments.
    pub fn call(&self, arguments: &[f32]) -> (Vec<f32>, Status) {
        match self {
            StatusPort32::One(port) => {
                let (result, status) = port(arguments[0]);
                (vec![result], status)
            }
        }
    }
}
