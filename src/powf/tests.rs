use super::{powf, powf_with};
use crate::powf_status;
use crate::rounding::{Downward, Nearest, TowardZero, Upward};
use crate::status::Status;

/// The status of the MPFR flag word of tests/mpfr/bivariate32.c (invalid 1, division by zero 2, overflow 4,
/// underflow 8, inexact 16).
fn status_of(mask: u32) -> Status {
    let mut status = Status::NONE;
    for (bit, flag) in [
        (1, Status::INVALID),
        (2, Status::DIVIDE_BY_ZERO),
        (4, Status::OVERFLOW),
        (8, Status::UNDERFLOW),
        (16, Status::INEXACT),
    ] {
        if mask & bit != 0 {
            status |= flag;
        }
    }
    status
}

/// The result bits and the MPFR flag word of one mode.
type Expected = (u32, u32);

/// The result and status in the order nearest, upward, downward, toward zero.
fn in_each_mode(x: u32, y: u32) -> [(u32, Status); 4] {
    let (x, y) = (f32::from_bits(x), f32::from_bits(y));
    let (n, u, d, z) = (
        powf_status::<Nearest>(x, y),
        powf_status::<Upward>(x, y),
        powf_status::<Downward>(x, y),
        powf_status::<TowardZero>(x, y),
    );
    [
        (n.0.to_bits(), n.1),
        (u.0.to_bits(), u.1),
        (d.0.to_bits(), d.1),
        (z.0.to_bits(), z.1),
    ]
}

/// The results and flags of MPFR (tests/mpfr/bivariate32.c) in each mode: exact powers, ordinary results, results
/// at the edges of the range, overflow and underflow.
#[test]
fn the_results_and_flags_in_each_mode_are_those_of_mpfr() {
    // x, y, then the result bits and MPFR's flag word in nearest, upward, downward and toward zero
    let cases: [(u32, u32, [Expected; 4]); 21] = [
        (
            0x4000_0000,
            0x3f00_0000,
            [
                (0x3fb5_04f3, 16),
                (0x3fb5_04f4, 16),
                (0x3fb5_04f3, 16),
                (0x3fb5_04f3, 16),
            ],
        ),
        (
            0x4040_0000,
            0x3f00_0000,
            [
                (0x3fdd_b3d7, 16),
                (0x3fdd_b3d8, 16),
                (0x3fdd_b3d7, 16),
                (0x3fdd_b3d7, 16),
            ],
        ),
        (
            0x4120_0000,
            0xc040_0000,
            [
                (0x3a83_126f, 16),
                (0x3a83_126f, 16),
                (0x3a83_126e, 16),
                (0x3a83_126e, 16),
            ],
        ),
        (
            0x3dcc_cccd,
            0x4120_0000,
            [
                (0x2edb_e701, 16),
                (0x2edb_e701, 16),
                (0x2edb_e700, 16),
                (0x2edb_e700, 16),
            ],
        ),
        (
            0x4000_0000,
            0xc315_0000,
            [
                (0x0000_0001, 0),
                (0x0000_0001, 0),
                (0x0000_0001, 0),
                (0x0000_0001, 0),
            ],
        ),
        (
            0x4000_0000,
            0xc316_0000,
            [
                (0x0000_0000, 24),
                (0x0000_0001, 24),
                (0x0000_0000, 24),
                (0x0000_0000, 24),
            ],
        ),
        (
            0x4000_0000,
            0x42fe_0000,
            [
                (0x7f00_0000, 0),
                (0x7f00_0000, 0),
                (0x7f00_0000, 0),
                (0x7f00_0000, 0),
            ],
        ),
        (
            0x4000_0000,
            0x4300_0000,
            [
                (0x7f80_0000, 20),
                (0x7f80_0000, 20),
                (0x7f7f_ffff, 20),
                (0x7f7f_ffff, 20),
            ],
        ),
        (
            0xc040_0000,
            0x4040_0000,
            [
                (0xc1d8_0000, 0),
                (0xc1d8_0000, 0),
                (0xc1d8_0000, 0),
                (0xc1d8_0000, 0),
            ],
        ),
        (
            0xc040_0000,
            0x4000_0000,
            [
                (0x4110_0000, 0),
                (0x4110_0000, 0),
                (0x4110_0000, 0),
                (0x4110_0000, 0),
            ],
        ),
        (
            0x3f80_0001,
            0x4b18_9680,
            [
                (0x4052_d05e, 16),
                (0x4052_d05e, 16),
                (0x4052_d05d, 16),
                (0x4052_d05d, 16),
            ],
        ),
        (
            0x3f00_0000,
            0x3f00_0000,
            [
                (0x3f35_04f3, 16),
                (0x3f35_04f4, 16),
                (0x3f35_04f3, 16),
                (0x3f35_04f3, 16),
            ],
        ),
        (
            0x40e0_0000,
            0x3eaa_aaab,
            [
                (0x3ff4_daee, 16),
                (0x3ff4_daef, 16),
                (0x3ff4_daee, 16),
                (0x3ff4_daee, 16),
            ],
        ),
        (
            0x2edb_e6ff,
            0x4060_0000,
            [
                (0x0554_ad2e, 16),
                (0x0554_ad2f, 16),
                (0x0554_ad2e, 16),
                (0x0554_ad2e, 16),
            ],
        ),
        (
            0x5015_02f9,
            0x4060_0000,
            [
                (0x799a_130c, 16),
                (0x799a_130c, 16),
                (0x799a_130b, 16),
                (0x799a_130b, 16),
            ],
        ),
        (
            0x4120_0000,
            0xc234_0000,
            [
                (0x0000_0001, 24),
                (0x0000_0001, 24),
                (0x0000_0000, 24),
                (0x0000_0000, 24),
            ],
        ),
        (
            0x4120_0000,
            0x4218_0000,
            [
                (0x7e96_7699, 16),
                (0x7e96_769a, 16),
                (0x7e96_7699, 16),
                (0x7e96_7699, 16),
            ],
        ),
        (
            0x4120_0000,
            0x421c_0000,
            [
                (0x7f80_0000, 20),
                (0x7f80_0000, 20),
                (0x7f7f_ffff, 20),
                (0x7f7f_ffff, 20),
            ],
        ),
        (
            0x4110_0000,
            0x3f00_0000,
            [
                (0x4040_0000, 0),
                (0x4040_0000, 0),
                (0x4040_0000, 0),
                (0x4040_0000, 0),
            ],
        ),
        (
            0x3fc0_0000,
            0x3fc0_0000,
            [
                (0x3feb_26a9, 16),
                (0x3feb_26a9, 16),
                (0x3feb_26a8, 16),
                (0x3feb_26a8, 16),
            ],
        ),
        (
            0x40a0_0000,
            0xbf80_0000,
            [
                (0x3e4c_cccd, 16),
                (0x3e4c_cccd, 16),
                (0x3e4c_cccc, 16),
                (0x3e4c_cccc, 16),
            ],
        ),
    ];
    for (x, y, expected) in cases {
        let got = in_each_mode(x, y);
        for (mode, (result, flags)) in expected.into_iter().enumerate() {
            assert_eq!(
                got[mode],
                (result, status_of(flags)),
                "{name}({x:#010x}, {y:#010x}) in mode {mode}",
                name = "powf"
            );
        }
    }
}

/// The plain function and the nearest mode agree, and every mode's function agrees with its status function.
#[test]
fn the_entry_points_agree() {
    for (x, y) in [
        (0x3fc0_0000u32, 0x3fc0_0000u32),
        (0x4000_0000, 0x3f00_0000),
        (0x3f80_0001, 0x4b18_9680),
    ] {
        let (x, y) = (f32::from_bits(x), f32::from_bits(y));
        assert_eq!(powf(x, y).to_bits(), powf_with::<Nearest>(x, y).to_bits());
        assert_eq!(
            powf_status::<Upward>(x, y).0.to_bits(),
            powf_with::<Upward>(x, y).to_bits()
        );
        assert_eq!(
            powf_status::<Downward>(x, y).0.to_bits(),
            powf_with::<Downward>(x, y).to_bits()
        );
        assert_eq!(
            powf_status::<TowardZero>(x, y).0.to_bits(),
            powf_with::<TowardZero>(x, y).to_bits()
        );
    }
}

#[test]
fn exact_roots_distinguish_squares_from_their_neighbors() {
    use super::accurate::exact_root;
    for root in [2, 3, 5, 7, 31, 255, 4095, u16::MAX as u32] {
        let square = root * root;
        assert_eq!(exact_root(square - 1), None);
        assert_eq!(exact_root(square), Some(root));
        assert_eq!(exact_root(square + 1), None);
    }
}
