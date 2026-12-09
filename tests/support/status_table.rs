//! The table of exception flags that exp must raise (`exp_status.txt`),
//! written by hand from IEEE 754 and independent of both the C and the port.
//! The Rust function and the C are each held to it.

/// One row: an argument and the flags letters ("OX", "-" for none) of each
/// rounding mode in the order nearest, upward, downward, toward zero.
pub struct Row {
    pub name: &'static str,
    pub bits: u64,
    pub flags: [&'static str; 4],
}

/// The rounding modes of a row's columns, as the oracle names them.
pub const MODES: [&str; 4] = ["nearest", "upward", "downward", "towardzero"];

pub fn rows() -> Vec<Row> {
    include_str!("exp_status.txt")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&'static str> = line.split_whitespace().collect();
            assert_eq!(
                fields.len(),
                6,
                "a row of exp_status.txt has 6 fields: {line}"
            );
            let bits = u64::from_str_radix(fields[1].strip_prefix("0x").unwrap(), 16).unwrap();
            Row {
                name: fields[0],
                bits,
                flags: [fields[2], fields[3], fields[4], fields[5]],
            }
        })
        .collect()
}
