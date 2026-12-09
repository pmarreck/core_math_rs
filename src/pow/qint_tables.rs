// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022, 2023 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated these tables into Rust from src/binary64/pow/qint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `M_ONE_Q`, `LOG2_Q`, `LOG2_INV_Q` and `ZERO_Q` are qint.h lines 165-192 (`ONE_Q`, which `cr_pow` does not use, is left out). `P_3` is the table `P_3` of qint.h (lines 1525-1544). `Q_3` is the table `Q_3` of qint.h (lines 1553-1569).

//! The constants and polynomials of the last iteration of `cr_pow` (`qint.h`). `P_3` is a polynomial approximating log(1+z) for |z| <= 2^-13, largest degree first.

use super::qint::{Qint, q};

/// `M_ONE_Q`: this encodes -1 (exact).
pub(super) const M_ONE_Q: Qint = q(0x8000000000000000, 0x0, 0x0, 0x0, 0, 0x1);

/// `LOG2_Q` approximates log(2), with absolute error < 2^-256.14.
pub(super) const LOG2_Q: Qint = q(
    0xb17217f7d1cf79ab,
    0xc9e3b39803f2f6af,
    0x40f343267298b62d,
    0x8a0d175b8baafa2b,
    -1,
    0x0,
);

/// `LOG2_INV_Q` approximates 2^12/log(2), with absolute error < 2^-52.96.
pub(super) const LOG2_INV_Q: Qint = q(0xb8aa3b295c17f0bc, 0x0, 0x0, 0x0, 12, 0x0);

/// `ZERO_Q`: this encodes 0 (exact).
pub(super) const ZERO_Q: Qint = q(0x0, 0x0, 0x0, 0x0, 0, 0x0);

// BEGIN GENERATED P_3 from pow/qint.h P_3 (tools/tables)
pub(super) const P_3: [Qint; 18] = [
    q(0xe38e39d490f62b2f, 0x0, 0x0, 0x0, -5, 0x1), // degree 18
    q(0xf0f0f1e1e1d4e1cf, 0xbbb343000334fd0f, 0x0, 0x0, -5, 0x0), // degree 17
    q(0xffffffffffff88b8, 0xc17633c5a3181e76, 0x0, 0x0, -5, 0x1), // degree 16
    q(0x8888888888885088, 0x8f6a4426b02f93be, 0x0, 0x0, -4, 0x0), // degree 15
    q(0x9249249249249249, 0x24a2676c009fc980, 0x0, 0x0, -4, 0x1), // degree 14
    q(0x9d89d89d89d89d89, 0xd8ab89d5a96621f1, 0x0, 0x0, -4, 0x0), // degree 13
    q(0xaaaaaaaaaaaaaaaa, 0xaaaaaaaaa815192a, 0x0, 0x0, -4, 0x1), // degree 12
    q(0xba2e8ba2e8ba2e8b, 0xa2e8ba2e899ae964, 0x0, 0x0, -4, 0x0), // degree 11
    q(
        0xcccccccccccccccc,
        0xcccccccccccccccd,
        0xcc491481418dc51,
        0x1cebff4e21be093e,
        -4,
        0x1,
    ), // degree 10
    q(
        0xe38e38e38e38e38e,
        0x38e38e38e38e38e3,
        0xba38ce3dcedbed7d,
        0xfa2cc6f77565683f,
        -4,
        0x0,
    ), // degree 9
    q(
        0xffffffffffffffff,
        0xffffffffffffffff,
        0xfffffffc6072860a,
        0x786bd58754911c58,
        -4,
        0x1,
    ), // degree 8
    q(
        0x9249249249249249,
        0x2492492492492492,
        0x492492481c930545,
        0xf0298bcd6e1b2310,
        -3,
        0x0,
    ), // degree 7
    q(
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaaaaaaaaab8,
        0xd8b61a619485f089,
        -3,
        0x1,
    ), // degree 6
    q(
        0xcccccccccccccccc,
        0xcccccccccccccccc,
        0xccccccccccccccd2,
        0xccc65d183d01d5ef,
        -3,
        0x0,
    ), // degree 5
    q(
        0xffffffffffffffff,
        0xffffffffffffffff,
        0xffffffffffffffff,
        0xffffffcdc3a6a23c,
        -3,
        0x1,
    ), // degree 4
    q(
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaa4aab50b70,
        -2,
        0x0,
    ), // degree 3
    q(0x8000000000000000, 0x0, 0x0, 0xd, -1, 0x1), // degree 2
    q(0x8000000000000000, 0x0, 0x0, 0x0, 0, 0x0),  // degree 1
];
// END GENERATED P_3

/// `Q_3` is a polynomial approximating exp(z) for |z| < 0.00016923, largest degree first.
// BEGIN GENERATED Q_3 from pow/qint.h Q_3 (tools/tables)
pub(super) const Q_3: [Qint; 15] = [
    q(0xc9cba547af749429, 0x0, 0x0, 0x0, -37, 0x0), // degree 14
    q(0xb092309ec73dd7db, 0x0, 0x0, 0x0, -33, 0x0), // degree 13
    q(0x8f76c77fc6c4bda8, 0xcd9aab7578033f6d, 0x0, 0x0, -29, 0x0), // degree 12
    q(0xd7322b3faa271c7d, 0xb3537cbfd60dcb9, 0x0, 0x0, -26, 0x0), // degree 11
    q(0x93f27dbbc4fae397, 0x780b69f6554de3d9, 0x0, 0x0, -22, 0x0), // degree 10
    q(0xb8ef1d2ab6399c7d, 0x560e44741a6a8e66, 0x0, 0x0, -19, 0x0), // degree 9
    q(0xd00d00d00d00d00d, 0xd00d00d00d00cf, 0x0, 0x0, -16, 0x0), // degree 8
    q(
        0xd00d00d00d00d00d,
        0xd00d00d00d00ce,
        0xca5a80878f19216b,
        0xd236a7fa15252936,
        -13,
        0x0,
    ), // degree 7
    q(
        0xb60b60b60b60b60b,
        0x60b60b60b60b60b6,
        0xb60b60be6ac2e60,
        0x800a9987617257e3,
        -10,
        0x0,
    ), // degree 6
    q(
        0x8888888888888888,
        0x8888888888888888,
        0x888888890ac16c5a,
        0xf78e687c535a714,
        -7,
        0x0,
    ), // degree 5
    q(
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaaaaaaaaaaa,
        0x6b3ad4c251cd03d5,
        -5,
        0x0,
    ), // degree 4
    q(
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaaaaaaaaaaa,
        0xaaaaaaaaaaaaaaaa,
        0x4df8c3de374c499e,
        -3,
        0x0,
    ), // degree 3
    q(0x8000000000000000, 0x0, 0x0, 0x1446e270, -1, 0x0), // degree 2
    q(0x8000000000000000, 0x0, 0x0, 0x262ce809, 0, 0x0), // degree 1
    q(0x8000000000000000, 0x0, 0x0, 0x0, 0, 0x0),   // degree 0
];
// END GENERATED Q_3
