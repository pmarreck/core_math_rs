/// Rows recorded from the pinned C with fesetround and -ffp-contract=off.
/// Columns give mode (nearest/up/down/zero), x, high, low, signed eps
/// and the two sums high + (low - eps) and high + (low + eps).
pub(crate) fn check_bounds(rows: &str, cases: usize, parts: [fn(f64) -> [f64; 5]; 4]) {
    let mut count = 0;
    let mut input = 0;
    let mut inputs = std::collections::BTreeSet::new();
    for line in rows.lines() {
        let row: Vec<_> = line
            .split_ascii_whitespace()
            .map(|s| u64::from_str_radix(s, 16).unwrap())
            .collect();
        assert_eq!(row.len(), 7, "malformed bounds row {line}");
        let mode = count % 4;
        if mode == 0 {
            input = row[1];
            assert!(inputs.insert(input), "duplicate bounds case {input:016x}");
        }
        assert_eq!((row[0], row[1]), (mode as u64, input));
        let got = parts[mode](f64::from_bits(input)).map(f64::to_bits);
        assert_eq!(got, &row[2..], "x={input:016x} mode={mode}");
        count += 1;
    }
    assert_eq!(count, cases * 4);
}
