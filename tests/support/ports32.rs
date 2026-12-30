//! The shapes of the binary32 ports under test, shared by the oracle's
//! comparisons, the tests of the tables of exception flags and the exhaustive
//! campaign. A function of two arguments (`atan2f`, `atan2pif`, `hypotf`,
//! `powf`, `compoundf`) has the shapes `Two`, whose arguments are in the C's
//! order (`atan2f(y, x)`, `powf(x, y)`).
#![allow(dead_code)]

use core_math_rs::Status;

/// The port under test.
#[derive(Clone, Copy)]
pub enum Port32 {
    One(fn(f32) -> f32),
    Two(fn(f32, f32) -> f32),
}

impl Port32 {
    /// The number of arguments: each input is this many bit patterns.
    pub fn arity(&self) -> usize {
        match self {
            Port32::One(_) => 1,
            Port32::Two(_) => 2,
        }
    }

    /// The results on the arguments.
    pub fn totals(&self, arguments: &[f32]) -> Vec<f32> {
        match self {
            Port32::One(port) => vec![port(arguments[0])],
            Port32::Two(port) => vec![port(arguments[0], arguments[1])],
        }
    }

    /// The result on the arguments given as bit patterns, one per argument.
    pub fn call_bits(&self, arguments: &[u32]) -> u32 {
        match self {
            Port32::One(port) => port(f32::from_bits(arguments[0])).to_bits(),
            Port32::Two(port) => {
                port(f32::from_bits(arguments[0]), f32::from_bits(arguments[1])).to_bits()
            }
        }
    }
}

/// A function that returns its result with its exception flags.
#[derive(Clone, Copy)]
pub enum StatusPort32 {
    One(fn(f32) -> (f32, Status)),
    Two(fn(f32, f32) -> (f32, Status)),
}

impl StatusPort32 {
    /// The number of arguments.
    pub fn arity(&self) -> usize {
        match self {
            StatusPort32::One(_) => 1,
            StatusPort32::Two(_) => 2,
        }
    }

    /// The results and flags on the arguments.
    pub fn call(&self, arguments: &[f32]) -> (Vec<f32>, Status) {
        match self {
            StatusPort32::One(port) => {
                let (result, status) = port(arguments[0]);
                (vec![result], status)
            }
            StatusPort32::Two(port) => {
                let (result, status) = port(arguments[0], arguments[1]);
                (vec![result], status)
            }
        }
    }

    /// The result bits and flags on the arguments given as bit patterns.
    pub fn call_bits(&self, arguments: &[u32]) -> (u32, Status) {
        let arguments: Vec<f32> = arguments.iter().map(|&bits| f32::from_bits(bits)).collect();
        let (results, status) = self.call(&arguments);
        (results[0].to_bits(), status)
    }
}
