//! The shapes of the ports under test, shared by the oracle's comparisons and
//! the tests of the tables of exception flags.
#![allow(dead_code)]

use core_math_rs::{RoundingUnproven, Status};

/// The port under test.
#[derive(Clone, Copy)]
pub enum Port {
    One(fn(f64) -> f64),
    Two(fn(f64, f64) -> f64),
    /// A function of two arguments whose C can give up on an input: the
    /// fallible form, which must fail exactly where the C gives up, and the
    /// total form, which must return the same result or approximation.
    TryTwo(
        fn(f64, f64) -> Result<f64, RoundingUnproven>,
        fn(f64, f64) -> f64,
    ),
}

impl Port {
    /// The number of arguments: each input is this many bit patterns.
    pub fn arity(&self) -> usize {
        match self {
            Port::One(_) => 1,
            Port::Two(_) | Port::TryTwo(..) => 2,
        }
    }

    /// The result on the arguments (the approximation where the function
    /// gives up), whatever the shape.
    pub fn total(&self, arguments: &[f64]) -> f64 {
        match self {
            Port::One(port) => port(arguments[0]),
            Port::Two(port) | Port::TryTwo(_, port) => port(arguments[0], arguments[1]),
        }
    }
}

/// A function that returns its result with its exception flags.
#[derive(Clone, Copy)]
pub enum StatusPort {
    One(fn(f64) -> (f64, Status)),
    Two(fn(f64, f64) -> (f64, Status)),
    /// A function that can give up on an input: the error carries the
    /// closest result the function has.
    TryOne(fn(f64) -> Result<(f64, Status), RoundingUnproven>),
    TryTwo(fn(f64, f64) -> Result<(f64, Status), RoundingUnproven>),
}

impl StatusPort {
    /// The number of arguments.
    pub fn arity(&self) -> usize {
        match self {
            StatusPort::One(_) | StatusPort::TryOne(_) => 1,
            StatusPort::Two(_) | StatusPort::TryTwo(_) => 2,
        }
    }

    /// Whether the function can give up on an input.
    pub fn can_give_up(&self) -> bool {
        matches!(self, StatusPort::TryOne(_) | StatusPort::TryTwo(_))
    }

    /// The result and flags on the arguments, or the error where the function
    /// gives up.
    pub fn call(&self, arguments: &[f64]) -> Result<(f64, Status), RoundingUnproven> {
        match self {
            StatusPort::One(port) => Ok(port(arguments[0])),
            StatusPort::Two(port) => Ok(port(arguments[0], arguments[1])),
            StatusPort::TryOne(port) => port(arguments[0]),
            StatusPort::TryTwo(port) => port(arguments[0], arguments[1]),
        }
    }
}
