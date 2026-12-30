// Correctly-rounded half revolution arctangent function of two binary32 values.
//
// Copyright (c) 2022-2025 Alexei Sibidanov.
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
// ExNative translated these tables into Rust from src/binary32/atan2pi/atan2pif.c of CORE-MATH at the revision pinned in flake.nix.

//! The coefficients of the numerator of the rational approximation (`cn` of `cr_atan2pif`).

use crate::b;

/// The coefficients of the numerator of the rational approximation (`cn` of `cr_atan2pif`).
// BEGIN GENERATED CN from binary32/atan2pi/atan2pif.c cn (tools/tables)
pub(super) const CN: [f64; 7] = [
    b(0x3fd45f306dc9c883),
    b(0x3fe988d83a142ada),
    b(0x3fe747bebf492057),
    b(0x3fd2cc5645094ff3),
    b(0x3faa0521c711ab66),
    b(0x3f6881b8058b9a0d),
    b(0x3efb16ff514a0af0),
];
// END GENERATED CN

/// The coefficients of its denominator (`cd` of `cr_atan2pif`).
// BEGIN GENERATED CD from binary32/atan2pi/atan2pif.c cd (tools/tables)
pub(super) const CD: [f64; 7] = [
    b(0x3ff0000000000000),
    b(0x4006b8b143a3f6da),
    b(0x4008421201d18ed5),
    b(0x3ff8221d086914eb),
    b(0x3fd670657e3a07ba),
    b(0x3fa0f4951fd1e72d),
    b(0x3f4b3874b8798286),
];
// END GENERATED CD

/// The coefficients of the double-double polynomial of the accurate path, each a high and a low part (`c` of `cr_atan2pif`).
// BEGIN GENERATED C from binary32/atan2pi/atan2pif.c c (tools/tables)
pub(super) const C: [[f64; 2]; 32] = [
    [b(0x3fd45f306dc9c883), b(0xbc76b01ec5513324)],
    [b(0xbfbb2995e7b7b604), b(0x3c5e402b0c13eedc)],
    [b(0x3fb04c26be3b06cf), b(0xbc3571d178a53ef0)],
    [b(0xbfa7483758e69c03), b(0x3c0819a6ed7aaf38)],
    [b(0x3fa21bb9452523ff), b(0xbc3234d866fb9807)],
    [b(0xbf9da1bace3cc54e), b(0xbbfc84f6ada49294)],
    [b(0x3f9912b1c23345dd), b(0xbc3534890fbc1650)],
    [b(0xbf95bade52f5f52a), b(0x3c3f783bafc832f6)],
    [b(0x3f932c69d084c5c0), b(0x3c3042d155953025)],
    [b(0xbf9127bcfb3e8c7d), b(0xbc385aae199a7b6b)],
    [b(0x3f8f0af43b11a731), b(0x3c28f03563566630)],
    [b(0xbf8c57e86801029e), b(0x3c2dcdf3e3b38eb4)],
    [b(0x3f8a136408617ea1), b(0x3c0a71affb36c6c4)],
    [b(0xbf8824ac7814ba37), b(0x3c28928b295c0898)],
    [b(0x3f86794e32ea5471), b(0x3c20b4334fb41e63)],
    [b(0xbf8501d57f643d97), b(0x3c2516785bf1376e)],
    [b(0x3f83adf02ff2400a), b(0xbc1b0e30bb8c8076)],
    [b(0xbf8267702f94faa0), b(0xbc17a4d3a1850cc6)],
    [b(0x3f810dce97099686), b(0x3c2fcc208eee2571)],
    [b(0xbf7eee49cdad8002), b(0xbbf9109b3f1bab82)],
    [b(0x3f7af93bc191a929), b(0x3c1069fd3b47d7b0)],
    [b(0xbf76240751b54675), b(0xbc172dc8cfd03b6f)],
    [b(0x3f70b61e84080884), b(0x3c0825824c80941b)],
    [b(0xbf66a72a8a74e3a5), b(0x3c08786a82fd117e)],
    [b(0x3f5aede3217d939d), b(0xbbb93b626982e1fe)],
    [b(0xbf4b66568f09ebee), b(0xbbd704a39121d0a5)],
    [b(0x3f373af3977fa973), b(0xbbbaa050e2244ea3)],
    [b(0xbf1fc69d85ed28c9), b(0x3bb867f17b764ca0)],
    [b(0x3f00c883a9270162), b(0xbb96842833896dd9)],
    [b(0xbed9a0b27b6dfe15), b(0x3b6427fc2f4e1327)],
    [b(0x3ea91e15e7ab5bdc), b(0xbb2730dbc6279d0d)],
    [b(0xbe67b1119c1ff867), b(0x3b0145f9980759c4)],
];
// END GENERATED C
