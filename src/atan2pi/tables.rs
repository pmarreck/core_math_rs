// Correctly-rounded atan2pi function for two binary64 values.
//
// Copyright (c) 2023-2025 Paul Zimmermann
//
// This file is part of the CORE-MATH project
// (https://core-math.gitlabpages.inria.fr/).
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//
// ExNative translated these tables into Rust from src/binary64/atan2pi/atan2pi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of atan2pi/atan2pi.c.

use crate::b;

/// The table `Xfast` of atan2pi/atan2pi.c.
// BEGIN GENERATED XFAST from atan2pi/atan2pi.c Xfast (tools/tables)
pub(super) const XFAST: [f64; 65] = [
    b(0x0000000000000000),
    b(0x3f98000000000000),
    b(0x3fa4000000000000),
    b(0x3fac000000000000),
    b(0x3fb2000000000000),
    b(0x3fb6000000000000),
    b(0x3fba000000000000),
    b(0x3fbe000000000000),
    b(0x3fc1000000000000),
    b(0x3fc3000000000000),
    b(0x3fc5000000000000),
    b(0x3fc7000000000000),
    b(0x3fc9000000000000),
    b(0x3fcb000000000000),
    b(0x3fcd000000000000),
    b(0x3fcf000000000000),
    b(0x3fd0800000000000),
    b(0x3fd1800000000000),
    b(0x3fd2800000000000),
    b(0x3fd3800000000000),
    b(0x3fd4800000000000),
    b(0x3fd5800000000000),
    b(0x3fd6800000000000),
    b(0x3fd7800000000000),
    b(0x3fd8800000000000),
    b(0x3fd9800000000000),
    b(0x3fda800000000000),
    b(0x3fdb800000000000),
    b(0x3fdc800000000000),
    b(0x3fdd800000000000),
    b(0x3fde800000000000),
    b(0x3fdf800000000000),
    b(0x3fe0400000000000),
    b(0x3fe0c00000000000),
    b(0x3fe1400000000000),
    b(0x3fe1c00000000000),
    b(0x3fe2400000000000),
    b(0x3fe2c00000000000),
    b(0x3fe3400000000000),
    b(0x3fe3c00000000000),
    b(0x3fe4400000000000),
    b(0x3fe4c00000000000),
    b(0x3fe5400000000000),
    b(0x3fe5c00000000000),
    b(0x3fe6400000000000),
    b(0x3fe6c00000000000),
    b(0x3fe7400000000000),
    b(0x3fe7c00000000000),
    b(0x3fe8400000000000),
    b(0x3fe8c00000000000),
    b(0x3fe9400000000000),
    b(0x3fe9c00000000000),
    b(0x3fea400000000000),
    b(0x3feac00000000000),
    b(0x3feb400000000000),
    b(0x3febc00000000000),
    b(0x3fec400000000000),
    b(0x3fecc00000000000),
    b(0x3fed400000000000),
    b(0x3fedc00000000000),
    b(0x3fee400000000000),
    b(0x3feec00000000000),
    b(0x3fef400000000000),
    b(0x3fefc00000000000),
    b(0x3ff0200000000000),
];
// END GENERATED XFAST

/// The table `err_fast` of atan2pi/atan2pi.c.
// BEGIN GENERATED ERR_FAST from atan2pi/atan2pi.c err_fast (tools/tables)
pub(super) const ERR_FAST: [f64; 65] = [
    b(0x3beae00000000000),
    b(0x3c11900000000000),
    b(0x3c0a000000000000),
    b(0x3c06100000000000),
    b(0x3c04d00000000000),
    b(0x3c03000000000000),
    b(0x3c01800000000000),
    b(0x3c00300000000000),
    b(0x3bfff00000000000),
    b(0x3bfd500000000000),
    b(0x3bfad00000000000),
    b(0x3bf8700000000000),
    b(0x3bf6300000000000),
    b(0x3bf4000000000000),
    b(0x3bf1d00000000000),
    b(0x3bef800000000000),
    b(0x3beba00000000000),
    b(0x3be8000000000000),
    b(0x3be4b00000000000),
    b(0x3be5300000000000),
    b(0x3be2100000000000),
    b(0x3bde800000000000),
    b(0x3bd9500000000000),
    b(0x3bd5000000000000),
    b(0x3bd1100000000000),
    b(0x3bcb400000000000),
    b(0x3bc5b00000000000),
    b(0x3bc8900000000000),
    b(0x3bcbc00000000000),
    b(0x3bce400000000000),
    b(0x3bd0200000000000),
    b(0x3bd0700000000000),
    b(0x3bd0f00000000000),
    b(0x3bd1000000000000),
    b(0x3bd1100000000000),
    b(0x3bd0d00000000000),
    b(0x3bd0b00000000000),
    b(0x3bd0600000000000),
    b(0x3bcf500000000000),
    b(0x3bce500000000000),
    b(0x3bcd900000000000),
    b(0x3bcc200000000000),
    b(0x3bcad00000000000),
    b(0x3bc9a00000000000),
    b(0x3bc8b00000000000),
    b(0x3bc7600000000000),
    b(0x3bc5f00000000000),
    b(0x3bc5000000000000),
    b(0x3bc3c00000000000),
    b(0x3bc2d00000000000),
    b(0x3bc1f00000000000),
    b(0x3bc0f00000000000),
    b(0x3bc0400000000000),
    b(0x3bbed00000000000),
    b(0x3bbdb00000000000),
    b(0x3bbc900000000000),
    b(0x3bbb700000000000),
    b(0x3bb9a00000000000),
    b(0x3bb8a00000000000),
    b(0x3bb8000000000000),
    b(0x3bb7400000000000),
    b(0x3bb6300000000000),
    b(0x3bb5d00000000000),
    b(0x3bb5200000000000),
    b(0x3ba5300000000000),
];
// END GENERATED ERR_FAST
