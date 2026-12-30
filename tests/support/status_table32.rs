//! The table of exception flags that a binary32 function must raise
//! (`binary32/NAME_status.txt`), written by hand from IEEE 754 and independent
//! of both the C and the port: the binary32 counterpart of
//! tests/support/status_table.rs, with the arguments as 32-bit patterns. The Rust
//! function and the C are each held to it.
#![allow(dead_code)] // the oracle does not read the directives, the table tests do

/// One row: an argument (or two, for a function of two arguments, in the C's
/// order) and the flags letters ("OX", "-" for none) of each rounding mode in
/// the order nearest, upward, downward, toward zero.
pub struct Row {
    pub name: &'static str,
    /// The bits of each argument.
    pub bits: Vec<u32>,
    pub flags: [&'static str; 4],
    /// The result IEEE 754 requires in each mode, where the table says it
    /// (`#! value`): the rows where CORE-MATH's C returns another one.
    pub values: [Option<u32>; 4],
    /// The modes in which the C is known to differ from the table, in its
    /// flags or its result (`#! c_differs`). The C is held to differ exactly
    /// there: a fix of the C, or a new deviation, fails the check.
    pub c_differs: Vec<&'static str>,
}

/// The rounding modes of a row's columns, as the oracle names them.
pub const MODES: [&str; 4] = ["nearest", "upward", "downward", "towardzero"];

/// The text of the table of each function of the registry
/// (`tests/support/functions32.rs`).
macro_rules! table_texts {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
        fn text(function: &str) -> &'static str {
            $(if function == stringify!($name) {
                return include_str!(concat!("binary32/", stringify!($name), "_status.txt"));
            })*
            panic!("no table of exception flags is registered for {function}")
        }
    };
}
for_each_function32!(table_texts);

/// The words after `#! KEY` of every such line of the table of `function`.
fn lines(function: &str, key: &str) -> Vec<Vec<&'static str>> {
    let prefix = format!("#! {key} ");
    text(function)
        .lines()
        .filter_map(|line| line.strip_prefix(prefix.as_str()))
        .map(|rest| rest.split_whitespace().collect())
        .collect()
}

fn bits(word: &str) -> u32 {
    u32::from_str_radix(word.strip_prefix("0x").unwrap(), 16).unwrap()
}

/// The rows of the table of `function`: `NAME BITS... NEAREST UPWARD DOWNWARD
/// TOWARDZERO`, with as many BITS as the function has arguments, and the
/// directives `#! value NAME N U D Z` (hexadecimal result bits of each mode,
/// `-` where the table does not say) and `#! c_differs NAME MODE...`.
pub fn rows(function: &str, arity: usize) -> Vec<Row> {
    let values = lines(function, "value");
    let differs = lines(function, "c_differs");
    let table = rows_without_directives(function, arity);
    for line in values.iter().chain(&differs) {
        assert!(
            table.iter().any(|row| row.name == line[0]),
            "a directive of {function}_status.txt names the row {}, which does not exist",
            line[0]
        );
    }
    table
        .into_iter()
        .map(|row| {
            let mut value = [None; 4];
            if let Some(line) = values.iter().find(|line| line[0] == row.name) {
                assert_eq!(line.len(), 5, "`#! value {}` needs four results", row.name);
                for (slot, word) in value.iter_mut().zip(&line[1..]) {
                    *slot = (*word != "-").then(|| bits(word));
                }
            }
            let c_differs = differs
                .iter()
                .find(|line| line[0] == row.name)
                .map(|line| {
                    for mode in &line[1..] {
                        assert!(MODES.contains(mode), "`#! c_differs` names the mode {mode}");
                    }
                    line[1..].to_vec()
                })
                .unwrap_or_default();
            Row {
                values: value,
                c_differs,
                ..row
            }
        })
        .collect()
}

fn rows_without_directives(function: &str, arity: usize) -> Vec<Row> {
    text(function)
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&'static str> = line.split_whitespace().collect();
            assert_eq!(
                fields.len(),
                arity + 5,
                "a row of {function}_status.txt has {} fields, not {}: {line}",
                fields.len(),
                arity + 5
            );
            Row {
                name: fields[0],
                bits: fields[1..=arity].iter().map(|word| bits(word)).collect(),
                flags: [
                    fields[arity + 1],
                    fields[arity + 2],
                    fields[arity + 3],
                    fields[arity + 4],
                ],
                values: [None; 4],
                c_differs: Vec::new(),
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
