// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated these tables into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `SC_1` is rows 1 to 64 of the table `SC` (lines 1144-1207 of tan.c).

//! The table `SC[i]` of `cr_tan`: for each i, 0 <= i < 256, xi = i/2^11 + SC[i][0], and SC[i][1] and SC[i][2] approximate sin2pi(xi) and cos2pi(xi) with 53+15 bits of accuracy.
//! Part 1: rows 1 to 64.

use crate::b;

// BEGIN GENERATED SC_1 from tan/tan.c SC (tools/tables)
pub(super) const SC_1: [[f64; 3]; 64] = [
    [
        b(0x0000000000000000),
        b(0x0000000000000000),
        b(0x3ff0000000000000),
    ], // 0
    [
        b(0xbdcc0f6c00000000),
        b(0x3f6921f892b900fe),
        b(0x3feffff621623fa0),
    ], // 1
    [
        b(0xbdc9c7935e000000),
        b(0x3f7921f0ea27ce01),
        b(0x3fefffd8858eca2e),
    ], // 2
    [
        b(0xbddd14d1ac000000),
        b(0x3f82d96af779b0bb),
        b(0x3fefffa72c986392),
    ], // 3
    [
        b(0xbdedba8f6a800000),
        b(0x3f8921d1ce2d0a1c),
        b(0x3fefff62169dddaa),
    ], // 4
    [
        b(0x3dfa6b7cdf000000),
        b(0x3f8f6a29bdb73770),
        b(0x3fefff0943c02419),
    ], // 5
    [
        b(0x3deb49618d000000),
        b(0x3f92d936d1506f3d),
        b(0x3feffe9cb44829c0),
    ], // 6
    [
        b(0xbdc398d6fc000000),
        b(0x3f95fd4d1e21de6d),
        b(0x3feffe1c687174b1),
    ], // 7
    [
        b(0xbe0e9e9a8c800000),
        b(0x3f99215597791e0a),
        b(0x3feffd886097afcf),
    ], // 8
    [
        b(0xbdf34e844c000000),
        b(0x3f9c454f2e9480c7),
        b(0x3feffce09ce95933),
    ], // 9
    [
        b(0xbdf989a8a4000000),
        b(0x3f9f693709b94f92),
        b(0x3feffc251dfbac0c),
    ], // 10
    [
        b(0x3e104a9b99000000),
        b(0x3fa146860e69a571),
        b(0x3feffb55e40a5c43),
    ], // 11
    [
        b(0xbdb56947c0000000),
        b(0x3fa2d865748774ad),
        b(0x3feffa72efff95d1),
    ], // 12
    [
        b(0xbdcc348768000000),
        b(0x3fa46a396d34121a),
        b(0x3feff97c420a8451),
    ], // 13
    [
        b(0x3df9e80552000000),
        b(0x3fa5fc00e6e4c65c),
        b(0x3feff871dacd8761),
    ], // 14
    [
        b(0x3dd3f11d74000000),
        b(0x3fa78dbaa97099eb),
        b(0x3feff753bb18af95),
    ], // 15
    [
        b(0x3dec039af4000000),
        b(0x3fa91f65fc0abc0a),
        b(0x3feff621e370ca7a),
    ], // 16
    [
        b(0x3dc53e1f80000000),
        b(0x3faab101bf74ac2e),
        b(0x3feff4dc54b00181),
    ], // 17
    [
        b(0x3e2114a649000000),
        b(0x3fac428d7de920e9),
        b(0x3feff3830f2e9043),
    ], // 18
    [
        b(0x3e0adf0ef4000000),
        b(0x3fadd40723a3cdfb),
        b(0x3feff21614b9d9ad),
    ], // 19
    [
        b(0xbe1d21f591800000),
        b(0x3faf656e1e9e59cd),
        b(0x3feff09565e83d77),
    ], // 20
    [
        b(0xbe14f54d70800000),
        b(0x3fb07b612d6be078),
        b(0x3fefef0102c634e3),
    ], // 21
    [
        b(0xbe11efec9a000000),
        b(0x3fb1440118ba7bd0),
        b(0x3fefed58ecf342da),
    ], // 22
    [
        b(0x3e2cc17ba8800000),
        b(0x3fb20c96cf0a7eed),
        b(0x3fefeb9d24646fa6),
    ], // 23
    [
        b(0x3de121dbe4000000),
        b(0x3fb2d5209628edf0),
        b(0x3fefe9cdacf99cff),
    ], // 24
    [
        b(0xbdd9ecf610000000),
        b(0x3fb39d9f103bf7f7),
        b(0x3fefe7ea854e6b08),
    ], // 25
    [
        b(0xbe004ede8e000000),
        b(0x3fb466116c629e5c),
        b(0x3fefe5f3af4ee201),
    ], // 26
    [
        b(0xbe01821cec000000),
        b(0x3fb52e773c9920c7),
        b(0x3fefe3e92c0e4108),
    ], // 27
    [
        b(0x3e0cdec726000000),
        b(0x3fb5f6d02131f0b2),
        b(0x3fefe1cafc7f1a24),
    ], // 28
    [
        b(0xbe0edece4d000000),
        b(0x3fb6bf1b2653648c),
        b(0x3fefdf99233c230c),
    ], // 29
    [
        b(0xbe02aa4d1c000000),
        b(0x3fb787585bc45f0f),
        b(0x3fefdd53a01d11d9),
    ], // 30
    [
        b(0x3dfd461592000000),
        b(0x3fb84f871e32cf68),
        b(0x3fefdafa74f16482),
    ], // 31
    [
        b(0x3e2f0cbd72800000),
        b(0x3fb917a71d3d2956),
        b(0x3fefd88da29f302e),
    ], // 32
    [
        b(0xbe15832470000000),
        b(0x3fb9dfb6c9865b06),
        b(0x3fefd60d2e14a6b1),
    ], // 33
    [
        b(0xbe12e81bf4000000),
        b(0x3fbaa7b706bfdbba),
        b(0x3fefd3791484ff50),
    ], // 34
    [
        b(0xbe31394141800000),
        b(0x3fbb6fa680a05c27),
        b(0x3fefd0d15a4b8471),
    ], // 35
    [
        b(0x3e171098ff000000),
        b(0x3fbc3785eba12b42),
        b(0x3fefce15fceddccf),
    ], // 36
    [
        b(0xbdfc3519e8000000),
        b(0x3fbcff53302f0590),
        b(0x3fefcb4703b969e1),
    ], // 37
    [
        b(0x3e42f522a5000000),
        b(0x3fbdc70fb84af16e),
        b(0x3fefc8646987fc1d),
    ], // 38
    [
        b(0xbdeae9bed8000000),
        b(0x3fbe8eb7f8a589e2),
        b(0x3fefc56e3b91ca3a),
    ], // 39
    [
        b(0x3e1f8868b2000000),
        b(0x3fbf564e87d2330f),
        b(0x3fefc264701f9a09),
    ], // 40
    [
        b(0xbe2b07985f800000),
        b(0x3fc00ee8835051f4),
        b(0x3fefbf47105f7439),
    ], // 41
    [
        b(0x3e1cbdaa94000000),
        b(0x3fc072a05e1d4d8e),
        b(0x3fefbc16172a9e36),
    ], // 42
    [
        b(0x3e337c5b90800000),
        b(0x3fc0d64df9619f0d),
        b(0x3fefb8d18b635327),
    ], // 43
    [
        b(0xbe3068b5fc800000),
        b(0x3fc139f09bc617f5),
        b(0x3fefb5797351da85),
    ], // 44
    [
        b(0xbe28ea6681800000),
        b(0x3fc19d8919fa4ec8),
        b(0x3fefb20dc7da8aff),
    ], // 45
    [
        b(0x3e36278ceb800000),
        b(0x3fc2011719d50b87),
        b(0x3fefae8e8bd4427f),
    ], // 46
    [
        b(0xbe2096df84000000),
        b(0x3fc264993433763a),
        b(0x3fefaafbcbfca356),
    ], // 47
    [
        b(0x3e29b2534f000000),
        b(0x3fc2c810967bbf70),
        b(0x3fefa7557d8d987e),
    ], // 48
    [
        b(0x3dd215b4e0000000),
        b(0x3fc32b7bfa25c91b),
        b(0x3fefa39bac71954b),
    ], // 49
    [
        b(0xbe194db891000000),
        b(0x3fc38edb9d29b39d),
        b(0x3fef9fce56700a6d),
    ], // 50
    [
        b(0x3e27727f7b800000),
        b(0x3fc3f22f7c3cce3a),
        b(0x3fef9bed7b8c8d8c),
    ], // 51
    [
        b(0xbe20cb3303800000),
        b(0x3fc45576971dd530),
        b(0x3fef97f925d53c83),
    ], // 52
    [
        b(0xbe09071106000000),
        b(0x3fc4b8b175c71e22),
        b(0x3fef93f14feb8022),
    ], // 53
    [
        b(0x3e262741e7800000),
        b(0x3fc51bdfa7ea30d5),
        b(0x3fef8fd5fe3efac8),
    ], // 54
    [
        b(0x3e3f8e16d0c00000),
        b(0x3fc57f00e80e6e12),
        b(0x3fef8ba733a1ceb1),
    ], // 55
    [
        b(0xbe076acbca000000),
        b(0x3fc5e2143b7bc1c2),
        b(0x3fef8764fad5e9bf),
    ], // 56
    [
        b(0xbe10a0f73a000000),
        b(0x3fc6451a76411746),
        b(0x3fef830f4ad232d8),
    ], // 57
    [
        b(0x3e3ca11d1bc00000),
        b(0x3fc6a8135d7bd143),
        b(0x3fef7ea625eb5af7),
    ], // 58
    [
        b(0xbe202f2362800000),
        b(0x3fc70afd74071191),
        b(0x3fef7a299d3f182a),
    ], // 59
    [
        b(0x3e2b34dcb8000000),
        b(0x3fc76dda08544b5c),
        b(0x3fef7599a1ac7ecd),
    ], // 60
    [
        b(0x3df161ff40000000),
        b(0x3fc7d0a7bf2d4aba),
        b(0x3fef70f64322da74),
    ], // 61
    [
        b(0xbe0c49b8b4000000),
        b(0x3fc83366ddb3de23),
        b(0x3fef6c3f7e7c2707),
    ], // 62
    [
        b(0x3e221da851000000),
        b(0x3fc8961743b14290),
        b(0x3fef6775552a6ba2),
    ], // 63
];
// END GENERATED SC_1
