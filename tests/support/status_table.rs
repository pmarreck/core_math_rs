//! The table of exception flags that a function must raise
//! (`NAME_status.txt`), written by hand from IEEE 754 and independent of both
//! the C and the port. The Rust function and the C are each held to it.
#![allow(dead_code)] // the oracle does not read the directives, the table tests do

/// One row: an argument (or two, for a function of two arguments) and the
/// flags letters ("OX", "-" for none) of each rounding mode in the order
/// nearest, upward, downward, toward zero.
pub struct Row {
    pub name: &'static str,
    /// The bits of each argument.
    pub bits: Vec<u64>,
    pub flags: [&'static str; 4],
}

/// The rounding modes of a row's columns, as the oracle names them.
pub const MODES: [&str; 4] = ["nearest", "upward", "downward", "towardzero"];

/// The text of the table of each function of the registry
/// (`tests/support/functions.rs`).
macro_rules! table_texts {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
        fn text(function: &str) -> &'static str {
            $(if function == stringify!($name) {
                return include_str!(concat!(stringify!($name), "_status.txt"));
            })*
            panic!("no table of exception flags is registered for {function}")
        }
    };
}
for_each_function!(table_texts);

/// The rows of the table of `function`: `NAME BITS... NEAREST UPWARD DOWNWARD
/// TOWARDZERO`, with as many BITS as the function has arguments.
pub fn rows(function: &str, arity: usize) -> Vec<Row> {
    text(function)
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&'static str> = line.split_whitespace().collect();
            assert_eq!(
                fields.len(),
                5 + arity,
                "a row of {function}_status.txt has {} fields: {line}",
                5 + arity
            );
            let bits = fields[1..=arity]
                .iter()
                .map(|field| u64::from_str_radix(field.strip_prefix("0x").unwrap(), 16).unwrap())
                .collect();
            Row {
                name: fields[0],
                bits,
                flags: [
                    fields[arity + 1],
                    fields[arity + 2],
                    fields[arity + 3],
                    fields[arity + 4],
                ],
            }
        })
        .collect()
}

/// The words after `#! KEY` in the table of `function`, or none.
pub fn directive(function: &str, key: &str) -> Vec<&'static str> {
    let prefix = format!("#! {key} ");
    text(function)
        .lines()
        .find_map(|line| line.strip_prefix(prefix.as_str()))
        .map(|rest| rest.split_whitespace().collect())
        .unwrap_or_default()
}
