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

/// The table `Pfast` of atan2pi/atan2pi.c.
// BEGIN GENERATED PFAST_3 from atan2pi/atan2pi.c Pfast (tools/tables)
pub(super) const PFAST_3: [[f64; 10]; 5] = [
    [
        b(0x3fe83bbec5cdee22),
        b(0x3c63109d8a8e65a0),
        b(0x3fe0e61d86071468),
        b(0xbc70ce73a0629f3a),
        b(0xbfd0df48647af38d),
        b(0x3fb51faf3ef252bd),
        b(0x3f8004acd4a116d1),
        b(0xbfa095bbfc1aab01),
        b(0x3f98c72288c10abf),
        b(0xbf81625a26153ddb),
    ], // i=60 71.122
    [
        b(0x3fe87ed0eadc5a2a),
        b(0x3c70af644a40cdf6),
        b(0x3fe0a31f5d8701b3),
        b(0xbc869be1c6d2f945),
        b(0xbfd09fbe60757b84),
        b(0x3fb53aa87a589b39),
        b(0x3f76077cad635afe),
        b(0xbf9ee45047defbd8),
        b(0x3f97d0507433a359),
        b(0xbf81d87365b117c3),
    ], // i=61 71.921
    [
        b(0x3fe8c0d9145cf49d),
        b(0x3c8bea3f44a38f50),
        b(0x3fe0611feb45139a),
        b(0x3c7e4854f5cf6588),
        b(0xbfd05ff21953a316),
        b(0x3fb54bf9c08c1d9d),
        b(0x3f69706e47ec6983),
        b(0xbf9cb4905caf6008),
        b(0x3f96d445cd02559a),
        b(0xbf82222e5ddeb730),
    ], // i=62 72.227
    [
        b(0x3fe901db3eeef187),
        b(0x3c8686643d96bf0f),
        b(0x3fe0201fffbf7f80),
        b(0x3c20002f3990d4c0),
        b(0xbfd01fff7ebe8004),
        b(0x3fb55451fb001307),
        b(0x3f50509ffc9bc308),
        b(0xbf9a9c997dbab5a8),
        b(0x3f95d54a31b98f7d),
        b(0xbf8244be978edbbc),
    ], // i=63 73.347
    [
        b(0x3fe941db699968ff),
        b(0xbc8de4c371fb2dda),
        b(0x3fdfc03fff80ff00),
        b(0x3c1f8e5851a6de00),
        b(0xbfcfc000fd82fff8),
        b(0x3fb55458a5aabd48),
        b(0xbf4f613ff970b10a),
        b(0xbf989c997e69f2a0),
        b(0x3f94d5602132646d),
        b(0xbf8244fb6e93a605),
    ], // i=64 73.751
];
// END GENERATED PFAST_3
