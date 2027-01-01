# core_math_rs

A pure Rust port, in progress, of the correctly rounded math functions of
[CORE-MATH](https://core-math.gitlabpages.inria.fr/). The Rust code follows the
pinned upstream operations and constants. The C code is built as a test oracle.

[![Mechatron Prime CI](https://img.shields.io/endpoint?url=https%3A%2F%2Fthelio-nixos.tail66c90.ts.net%2Fbadges%2Fcore_math_rs.json&style=for-the-badge)](https://thelio-nixos.tail66c90.ts.net/mechatron-prime/)

Coverage by format and function is below. Every CORE-MATH function of every
format has a row; the table is generated, and `./test` fails when it is stale.
A function that is not ported yet is listed as such.

- Pinned CORE-MATH revision: `441f0ee772d5643ff21b223ebdaf320505302694` of
  `https://gitlab.inria.fr/core-math/core-math.git` (MIT). The single
  `coreMathSource` in `flake.nix` supplies the C oracle, worst cases,
  tables and coverage inventory for every format.
- The crate has no dependency except `libm` (for `fma` on targets without a
  fused multiply-add instruction) and no `unsafe`.
- CORE-MATH's C is never part of a program. It is built only by tests, as an
  oracle.

## Coverage

What the crate's public API offers, per function and format. The columns are
what its exports give: the plain function (rounds to nearest), the
`NAME_with::<R>` form (all four rounding modes, chosen by the type `R`), the
`NAME_status::<R>` form (the result with its exception status) and the
`try_NAME` form (an error instead of a result that is not proven correctly
rounded). `yes` means the export exists; `-` means it does not.

The table is generated from the pinned C source (its functions) and from
`src/lib.rs` (the exports) by `tools/coverage/generate.lua`, and `./test`
requires the committed text to equal the generated one, so a function cannot
be exported without its row or listed without existing. To update it after a
change to the exports:

```sh
nix develop -c luajit tools/coverage/generate.lua --c CORE_MATH_CHECKOUT --write
```

<!-- BEGIN GENERATED coverage (tools/coverage/generate.lua; regenerate with: nix develop -c luajit tools/coverage/generate.lua --c CORE_MATH_CHECKOUT --write) -->

| Format | Ported |
| --- | --- |
| binary64 (double precision) | 41 of 41 |
| binary32 (single precision) | 8 of 42 |
| binary16 (half precision) | 5 of 43 |
| bfloat16 (binaryb16 upstream) | 0 of 43 |
| binary128 (quadruple precision) | 0 of 16 |
| binary80 (x87 extended precision) | 0 of 10 |
| all formats | 54 of 195 |

<details open>
<summary>binary64 (double precision): 41 of 41 functions ported</summary>

| Function | State | Nearest | All four modes (`_with`) | Status (`_status`) | `try_` form |
| --- | --- | --- | --- | --- | --- |
| `acos` | ported | yes | yes | yes | - |
| `acosh` | ported | yes | yes | yes | - |
| `acospi` | ported | yes | yes | yes | - |
| `asin` | ported | yes | yes | yes | - |
| `asinh` | ported | yes | yes | yes | - |
| `asinpi` | ported | yes | yes | yes | - |
| `atan` | ported | yes | yes | yes | - |
| `atan2` | ported | yes | yes | yes | yes |
| `atan2pi` | ported | yes | yes | yes | - |
| `atanh` | ported | yes | yes | yes | - |
| `atanpi` | ported | yes | yes | yes | - |
| `cbrt` | ported | yes | yes | yes | - |
| `cos` | ported | yes | yes | yes | - |
| `cosh` | ported | yes | yes | yes | - |
| `cospi` | ported | yes | yes | yes | - |
| `erf` | ported | yes | yes | yes | - |
| `erfc` | ported | yes | yes | yes | - |
| `exp` | ported | yes | yes | yes | - |
| `exp10` | ported | yes | yes | yes | - |
| `exp10m1` | ported | yes | yes | yes | - |
| `exp2` | ported | yes | yes | yes | - |
| `exp2m1` | ported | yes | yes | yes | - |
| `expm1` | ported | yes | yes | yes | - |
| `hypot` | ported | yes | yes | yes | - |
| `lgamma` | ported | yes | yes | yes | - |
| `log` | ported | yes | yes | yes | - |
| `log10` | ported | yes | yes | yes | - |
| `log10p1` | ported | yes | yes | yes | - |
| `log1p` | ported | yes | yes | yes | - |
| `log2` | ported | yes | yes | yes | - |
| `log2p1` | ported | yes | yes | yes | - |
| `pow` | ported | yes | yes | yes | yes |
| `rsqrt` | ported | yes | yes | yes | - |
| `sin` | ported | yes | yes | yes | - |
| `sincos` | ported | yes | yes | yes | - |
| `sinh` | ported | yes | yes | yes | - |
| `sinpi` | ported | yes | yes | yes | - |
| `tan` | ported | yes | yes | yes | - |
| `tanh` | ported | yes | yes | yes | - |
| `tanpi` | ported | yes | yes | yes | - |
| `tgamma` | ported | yes | yes | yes | - |

</details>

<details open>
<summary>binary32 (single precision): 8 of 42 functions ported</summary>

| Function | State | Nearest | All four modes (`_with`) | Status (`_status`) | `try_` form |
| --- | --- | --- | --- | --- | --- |
| `acosf` | not yet ported |  |  |  |  |
| `acoshf` | not yet ported |  |  |  |  |
| `acospif` | not yet ported |  |  |  |  |
| `asinf` | not yet ported |  |  |  |  |
| `asinhf` | not yet ported |  |  |  |  |
| `asinpif` | not yet ported |  |  |  |  |
| `atanf` | not yet ported |  |  |  |  |
| `atan2f` | ported | yes | yes | yes | - |
| `atan2pif` | ported | yes | yes | yes | - |
| `atanhf` | not yet ported |  |  |  |  |
| `atanpif` | not yet ported |  |  |  |  |
| `cbrtf` | not yet ported |  |  |  |  |
| `compoundf` | ported | yes | yes | yes | - |
| `cosf` | not yet ported |  |  |  |  |
| `coshf` | not yet ported |  |  |  |  |
| `cospif` | not yet ported |  |  |  |  |
| `erff` | not yet ported |  |  |  |  |
| `erfcf` | not yet ported |  |  |  |  |
| `expf` | ported | yes | yes | yes | - |
| `exp10f` | not yet ported |  |  |  |  |
| `exp10m1f` | not yet ported |  |  |  |  |
| `exp2f` | not yet ported |  |  |  |  |
| `exp2m1f` | not yet ported |  |  |  |  |
| `expm1f` | not yet ported |  |  |  |  |
| `hypotf` | ported | yes | yes | yes | - |
| `lgammaf` | not yet ported |  |  |  |  |
| `logf` | ported | yes | yes | yes | - |
| `log10f` | not yet ported |  |  |  |  |
| `log10p1f` | not yet ported |  |  |  |  |
| `log1pf` | not yet ported |  |  |  |  |
| `log2f` | not yet ported |  |  |  |  |
| `log2p1f` | not yet ported |  |  |  |  |
| `powf` | ported | yes | yes | yes | - |
| `rsqrtf` | not yet ported |  |  |  |  |
| `sinf` | ported | yes | yes | yes | - |
| `sincosf` | not yet ported |  |  |  |  |
| `sinhf` | not yet ported |  |  |  |  |
| `sinpif` | not yet ported |  |  |  |  |
| `tanf` | not yet ported |  |  |  |  |
| `tanhf` | not yet ported |  |  |  |  |
| `tanpif` | not yet ported |  |  |  |  |
| `tgammaf` | not yet ported |  |  |  |  |

</details>

<details open>
<summary>binary16 (half precision): 5 of 43 functions ported</summary>

| Function | State | Nearest | All four modes (`_with`) | Status (`_status`) | `try_` form |
| --- | --- | --- | --- | --- | --- |
| `acosf16` | not yet ported |  |  |  |  |
| `acoshf16` | not yet ported |  |  |  |  |
| `acospif16` | not yet ported |  |  |  |  |
| `asinf16` | not yet ported |  |  |  |  |
| `asinhf16` | not yet ported |  |  |  |  |
| `asinpif16` | not yet ported |  |  |  |  |
| `atanf16` | not yet ported |  |  |  |  |
| `atan2f16` | not yet ported |  |  |  |  |
| `atan2pif16` | not yet ported |  |  |  |  |
| `atanhf16` | not yet ported |  |  |  |  |
| `atanpif16` | not yet ported |  |  |  |  |
| `cbrtf16` | not yet ported |  |  |  |  |
| `compoundf16` | not yet ported |  |  |  |  |
| `cosf16` | not yet ported |  |  |  |  |
| `coshf16` | not yet ported |  |  |  |  |
| `cospif16` | not yet ported |  |  |  |  |
| `erff16` | not yet ported |  |  |  |  |
| `erfcf16` | not yet ported |  |  |  |  |
| `expf16` | ported | yes | yes | yes | - |
| `exp10f16` | not yet ported |  |  |  |  |
| `exp10m1f16` | not yet ported |  |  |  |  |
| `exp2f16` | not yet ported |  |  |  |  |
| `exp2m1f16` | not yet ported |  |  |  |  |
| `expm1f16` | not yet ported |  |  |  |  |
| `hypotf16` | not yet ported |  |  |  |  |
| `lgammaf16` | not yet ported |  |  |  |  |
| `logf16` | ported | yes | yes | yes | - |
| `log10f16` | not yet ported |  |  |  |  |
| `log10p1f16` | not yet ported |  |  |  |  |
| `log1pf16` | not yet ported |  |  |  |  |
| `log2f16` | not yet ported |  |  |  |  |
| `log2p1f16` | not yet ported |  |  |  |  |
| `powf16` | not yet ported |  |  |  |  |
| `rsqrtf16` | ported | yes | yes | yes | - |
| `sinf16` | ported | yes | yes | yes | - |
| `sincosf16` | not yet ported |  |  |  |  |
| `sinhf16` | not yet ported |  |  |  |  |
| `sinpif16` | not yet ported |  |  |  |  |
| `sqrtf16` | ported | yes | yes | yes | - |
| `tanf16` | not yet ported |  |  |  |  |
| `tanhf16` | not yet ported |  |  |  |  |
| `tanpif16` | not yet ported |  |  |  |  |
| `tgammaf16` | not yet ported |  |  |  |  |

</details>

<details>
<summary>bfloat16 (binaryb16 upstream): 0 of 43 functions ported</summary>

| Function | State | Nearest | All four modes (`_with`) | Status (`_status`) | `try_` form |
| --- | --- | --- | --- | --- | --- |
| `acos` | not yet ported |  |  |  |  |
| `acosh` | not yet ported |  |  |  |  |
| `acospi` | not yet ported |  |  |  |  |
| `asin` | not yet ported |  |  |  |  |
| `asinh` | not yet ported |  |  |  |  |
| `asinpi` | not yet ported |  |  |  |  |
| `atan` | not yet ported |  |  |  |  |
| `atan2` | not yet ported |  |  |  |  |
| `atan2pi` | not yet ported |  |  |  |  |
| `atanh` | not yet ported |  |  |  |  |
| `atanpi` | not yet ported |  |  |  |  |
| `cbrt` | not yet ported |  |  |  |  |
| `compound` | not yet ported |  |  |  |  |
| `cos` | not yet ported |  |  |  |  |
| `cosh` | not yet ported |  |  |  |  |
| `cospi` | not yet ported |  |  |  |  |
| `erf` | not yet ported |  |  |  |  |
| `erfc` | not yet ported |  |  |  |  |
| `exp` | not yet ported |  |  |  |  |
| `exp10` | not yet ported |  |  |  |  |
| `exp10m1` | not yet ported |  |  |  |  |
| `exp2` | not yet ported |  |  |  |  |
| `exp2m1` | not yet ported |  |  |  |  |
| `expm1` | not yet ported |  |  |  |  |
| `hypot` | not yet ported |  |  |  |  |
| `lgamma` | not yet ported |  |  |  |  |
| `log` | not yet ported |  |  |  |  |
| `log10` | not yet ported |  |  |  |  |
| `log10p1` | not yet ported |  |  |  |  |
| `log1p` | not yet ported |  |  |  |  |
| `log2` | not yet ported |  |  |  |  |
| `log2p1` | not yet ported |  |  |  |  |
| `pow` | not yet ported |  |  |  |  |
| `rsqrt` | not yet ported |  |  |  |  |
| `sin` | not yet ported |  |  |  |  |
| `sincos` | not yet ported |  |  |  |  |
| `sinh` | not yet ported |  |  |  |  |
| `sinpi` | not yet ported |  |  |  |  |
| `sqrt` | not yet ported |  |  |  |  |
| `tan` | not yet ported |  |  |  |  |
| `tanh` | not yet ported |  |  |  |  |
| `tanpi` | not yet ported |  |  |  |  |
| `tgamma` | not yet ported |  |  |  |  |

</details>

<details>
<summary>binary128 (quadruple precision): 0 of 16 functions ported</summary>

| Function | State | Nearest | All four modes (`_with`) | Status (`_status`) | `try_` form |
| --- | --- | --- | --- | --- | --- |
| `acos` | not yet ported |  |  |  |  |
| `asin` | not yet ported |  |  |  |  |
| `atan` | not yet ported |  |  |  |  |
| `atan2` | not yet ported |  |  |  |  |
| `cbrt` | not yet ported |  |  |  |  |
| `cos` | not yet ported |  |  |  |  |
| `exp` | not yet ported |  |  |  |  |
| `exp10` | not yet ported |  |  |  |  |
| `exp2` | not yet ported |  |  |  |  |
| `expm1` | not yet ported |  |  |  |  |
| `hypot` | not yet ported |  |  |  |  |
| `log` | not yet ported |  |  |  |  |
| `rsqrt` | not yet ported |  |  |  |  |
| `sin` | not yet ported |  |  |  |  |
| `sqrt` | not yet ported |  |  |  |  |
| `tan` | not yet ported |  |  |  |  |

</details>

<details>
<summary>binary80 (x87 extended precision): 0 of 10 functions ported</summary>

| Function | State | Nearest | All four modes (`_with`) | Status (`_status`) | `try_` form |
| --- | --- | --- | --- | --- | --- |
| `atan2` | not yet ported |  |  |  |  |
| `cbrt` | not yet ported |  |  |  |  |
| `cos` | pending upstream (worst cases only) |  |  |  |  |
| `exp` | not yet ported |  |  |  |  |
| `exp2` | not yet ported |  |  |  |  |
| `hypot` | not yet ported |  |  |  |  |
| `log2` | not yet ported |  |  |  |  |
| `pow` | not yet ported |  |  |  |  |
| `rsqrt` | not yet ported |  |  |  |  |
| `sin` | pending upstream (worst cases only) |  |  |  |  |

</details>

<!-- END GENERATED coverage -->

## Related work

Correct rounding is what makes math functions reproducible across
platforms: the correctly rounded result is unique, so every correct
implementation gives the same bits. CORE-MATH is the upstream of much of
this field rather than one competitor among many.

- **Other correctly rounded libraries.** [CRlibm](https://github.com/taschini/crlibm)
  (ENS Lyon, binary64) is CORE-MATH's predecessor and no longer maintained.
  RLIBM (Rutgers) generates its polynomials by linear programming, so one
  implementation is correct for several formats and every rounding mode; it
  covers float32, bfloat16 and posits rather than all of binary64.
  [LLVM libc](https://libc.llvm.org/math) aims at correct rounding in all
  four modes, tests against MPFR and CORE-MATH, and since 2026 backs MSVC's
  math under `/Zc:cmath`
  ([Microsoft](https://devblogs.microsoft.com/cppblog/bringing-correctly-rounded-math-to-production-with-llvm-libc/)).
- **Adoption of CORE-MATH's code.** glibc has taken CORE-MATH's binary32
  functions, and reportedly seven binary64 functions from release 2.43; AMD
  libm 4.2 reportedly takes `tanhf` from it (both reported in a
  [Julia forum thread](https://discourse.julialang.org/t/msvc-is-experimenting-with-correctly-rounded-math-llvm-libc/139402),
  not confirmed here against the release notes).
- **The reference.** [MPFR](https://www.mpfr.org/) is correctly rounded at
  any precision, but far too slow for production; it is what correct
  rounding is tested against (this crate checks its atan2 exception table
  with it).
- **Fast libraries that are not correctly rounded.** glibc's older code,
  musl, Rust's `libm` crate, Intel's SVML and AMD's AOCL are usually within
  an ulp, but their results differ between platforms and versions.
- **Deterministic without being correct.** Reproducible summation (ReproBLAS,
  Intel MKL's conditional numerical reproducibility), software floating
  point (Berkeley SoftFloat, for the basic operations only) and fixed-point
  libraries reach determinism by fixing one implementation.
- **In Rust.** [`core-math`](https://docs.rs/crate/core-math/1.0.0) and
  `core-math-sys` are safe bindings to the C library, not a port (they need
  a C toolchain); [`metallic`](https://docs.rs/metallic) is pure Rust but
  aims at errors below one ulp, not correct rounding. This crate is, as far
  as we know, the first pure-Rust port of CORE-MATH: no C at all, typed
  errors instead of `exit`, rounding modes that also work on WebAssembly,
  and every function compared with the C bit for bit by an oracle check (its
  worst cases, special values and 12 million random inputs in each of its
  modes).

## Rounding modes

Every function rounds to nearest. The functions whose row in the coverage table
has a `_with` form also come in all four IEEE 754 modes: `NAME_with::<R>(x)`
(`NAME_with::<R>(x, y)` for two arguments) with `R` one of `Nearest`, `Upward`, `Downward` and
`TowardZero`. They give the bits of CORE-MATH's `cr_NAME` run under
`fesetround` of that mode, with the mode chosen by the type and never by the
hardware (changing the hardware mode under Rust code is undefined behavior,
and WebAssembly has none). `exp(x)` is `exp_with::<Nearest>(x)` and compiles to
the same code as before there were modes, as does every plain function that has modes. The helpers in `src/rounding.rs`
(`round_sum`, `round_product`, `round_fma`, `overflow`, `underflow`) emulate
the operations of the mode exactly, from round-to-nearest arithmetic and one
fused multiply-add (integer arithmetic for `round_fma`'s rare operands; see
Proofs for which are proven); the mode-dependent operations of the C go
through them, and the fast path's
intermediates stay in round-to-nearest. The oracle runs the C in each mode
(`oracle evalm`, built with `-frounding-math`) and compares on the same inputs.

`log` is the same with less to emulate: its accurate path is exact integer
arithmetic, so in a directed mode only the rounding test of its two fast paths
and the last sum of the accurate path depend on the mode. The test is
`round_pair_scaled` (`src/rounding/scaled.rs`), which gives the C's answer from
two round-to-nearest sums of the result moved half a gap, for a result of any
binade and sign, and refuses (the C's own test then runs) when the answer is a
power of two or leaves the binade. `log(1)` is +0 in every mode. `log` itself
is instruction for instruction the code it was before the modes.

`log10` is `log` over again (the same fast path and integer accurate path, with
one more exact case), and `log2` has `log`'s rounding test (`round_pair_scaled`,
then the C's own test with the sums in the mode) on a floating-point accurate
path, `as_log2_refine`, every floating-point operation of which is rounded in
the mode as the C's is (`round_sum`, `round_product`, `round_fma` and the
double-double helpers of `src/rounding/dd.rs`), the table index and the last
sum included, so that the sign of a tail far below the result is the C's. The exact cases are `log2` of a power of
two and `log10` of 10^n for n from 0 to 22: an integer in every mode (the C
returns them before any arithmetic), `+0` for 1, never `-0`, and no flag. They
are the only exact cases, since the logarithm of any other positive double is
irrational. The oracle's worst cases are for round-to-nearest, so they do not
hold inputs where the C's mode test and its plain-sum form differ, or where one
operation of an accurate path matters; the controls for those, and for the table
index of `log2`, are unit tests.

`cbrt` and `rsqrt` read the hardware mode in the C (`get_rounding_mode`) and
otherwise rely on it: both end with a correction `y - dy` whose hardware
rounding is the mode's. Here that subtraction is `round_sum` (Fast2Sum and a
step to the neighbor on the side of the error, proven for every pair of
doubles; see Proofs), except on a fast path taken only where the conditions
of a lemma hold, which the code checks: there it is `round_sum_biased`
(`src/rounding/biased_sum.rs`: the correction moved
toward the mode by just under half the gap between doubles, then one addition
to nearest). The lemmas (`tests/proofs/cbrt_biased_*.smt2` and
`rsqrt_biased_*.smt2`, see Proofs) state that under those conditions, and
where the C's own test after the sum does not fire (cbrt's residual against
2^-75, rsqrt's `d <= 23 || de > 100`), the biased sum is the IEEE 754 sum
rounded in the mode; Bitwuzla and cvc5 prove them for every pair of doubles.
Where cbrt's test fires on the biased sum, the sum and the test are redone
exactly. The other operations of the first iteration stay in round-to-nearest,
on the argument that the C's own test against 2^-75 absorbs the difference
(argued, not proven; the oracle's comparison with the C finds no difference in
any mode). Where that test sends the argument to the second iteration (about 2^-22
of them), the accurate path is the whole of the C's computation with every
operation rounded in the mode (`src/cbrt/exact.rs`: the helpers of
`src/rounding/dd.rs`, `round_div` and `round_fma`), because the sign of a
residual 2^-98 below the result is what that iteration decides on, and the
operations in round-to-nearest need not agree with the C's on it (the 2026-12
audit of the accurate paths, after `asin`'s: six arguments of `asin` came out
wrong in a directed mode). Its unit tests hold the C's `y1`, `dy` and result,
recorded under `fesetround`, equal to the port's in every mode on 20000 arguments, with
the second iteration forced on as well. `cbrt` rounds a perfect
cube to its exact root in every mode, and keeps its list of hard cases for the
directed modes; `rsqrt`'s refinement is integer arithmetic and takes the mode
only in its last step (nearest rounds, upward adds one unit, downward and
toward zero truncate). `rsqrt(+-0)` is `+-inf`, `rsqrt` of a negative number is
NaN, and the reciprocal square root of a power of 4 is exact. `log1p` is `log`'s
design (`round_pair_scaled` for the fast path), with an accurate path in which every
floating-point operation is rounded in the mode as the C's is under `fesetround`
(`src/log1p/refine.rs`, with the double-double helpers of `src/rounding/dd.rs`;
unit tests hold its double-double equal, bit for bit and in every mode, to the C's
on 20000 arguments), plus a closed form for |x| < 2^-53, where the C computes `fma(|x|,
-2^-54, x)`, whose product is below the 2^-969 the helpers handle: the result is
`x`, or the double just below `x` downward (and toward zero for a positive `x`).

`log2p1` and `log10p1` have `log`'s fast path (`round_pair_scaled`, then `c_test`,
the C's own test as the C runs it, where that declines) and an accurate path of
two parts. Its exact `dint64_t` arithmetic is integer arithmetic and takes the
mode in its last sum, as `log`'s does, and in the one division that seeds the
reciprocal of `1 + x` (`round_div`). Its polynomial for 2^-105
(`log2p1`) or 2^-900 (`log10p1`) <= |x| < 2^-5 runs in the mode in the C (`fma`,
`fast_two_sum`, `a_mul` and `s_mul` each round in it) and is emulated operation
by operation (`round_fma`, `round_sum` and `round_product`): with
round-to-nearest intermediates and the mode's last sum, one or two arguments
per directed mode in the oracle's input set (about 16 million rows per function
and mode, duplicates not removed) were rounded one unit away from the C, and
MPFR's result was the C's (MPFR was run on those arguments). Below the
polynomial's range the C scales `x` by 2^106, forms a double-double product with
`s_mul`, rounds it, and corrects the result by a fused multiply-add whose
product falls below 2^-969 and whose result may be subnormal. That range
(`tiny`) is the same emulation: each operation of the C is `round_sum`,
`round_product` or `round_fma` in the mode, all exact for every input (the
helpers' fallback is integer arithmetic where their fast form does not apply),
so there is no rounding shortcut there. The closed form the port used before
(the mode's rounding of the exact position of the product, from integers) is
kept in the tests only, as an independent reference: a unit test holds `tiny`
equal to it in the four modes on subnormal and normal arguments of the range.
`log2p1` has the C's special value `0x0.2c316a14459d8p-1022` (the C returns
`fma(+-2^-600, 2^-600, +-c)`, which is `round_fma` too). The status functions
decide underflow at the least normal result from the exact position of the
product (`tiny_after_rounding`), checked against MPFR in the status tables. The
results are exact where `1 + x` is a power of two (`log2p1`: `x = 2^n - 1` for
n up to 53, and `2^-k - 1`) or ten (`log10p1`: `10^n - 1` for n up to 15), in
every mode. `log2p1`'s accurate path would return a wrong value for a negative
power of two (`-0.25` to `-2^-5`; by reading the C, which counts the sign bit in the
exponent of a power of two it takes for exact; not run). A unit test shows that the
fast path's own test decides each of these four arguments in all four modes, so they
do not reach that line.

`sin` in a directed mode keeps the approximation of its fast paths in
round-to-nearest and replaces CORE-MATH's rounding test with the same
`round_pair_scaled` as `log`; where that refuses (the sum leaves the binade of
`fh`, about 1 argument in 20) the sum `fh + fl` is split exactly into its
nearest double and the error, and when the error is larger than the
approximation's error bound the mode's result is that double or its neighbor on
the error's side, chosen without a branch; within the bound the accurate path
decides (a few arguments in a thousand, as in the C). The
accurate paths are integer arithmetic up to their last addition, so only that
addition, and the double-double operations of the small-argument path, go
through the helpers. For |x| < 2^-26 the C computes `fma(x, -0x1p-54, x)`, whose
products fall below the 2^-969 the helpers handle, so that range is decided
exactly instead: the result is `x` or its neighbor toward zero, as the mode
says (the least subnormal gives zero toward zero).

`cos` is `sin`'s design with `cos`'s own fast paths and accurate path: the
approximations are copies that stop before the rounding test (`src/cos/approx.rs`),
the test is the one `sin` uses (`decide` in `src/rounding/decide.rs`, moved there
from `sin` so that both import it), and the accurate path is integer arithmetic up
to its last addition, which is `round_sum::<R>`, and the four sums of its table of
exceptions. Those four arguments (0x1.8000000000009p-23 and three more) have a
cosine just above a double, which the C's table gives as a sum of two doubles
added in the mode: the fast path decides them in round-to-nearest (both ends of
its interval round to the double), but not in a directed mode, where they reach
the table. For |x| < 2^-27 the C computes `fma(x, -x, 1.0)`; that range is
`round_fma::<R>(x, -x, 1.0)`, which gives 1 to nearest and upward and the double
just below 1 downward and toward zero (and 1 for the zeros).

`tan` has a division, which the directed modes do not need to emulate. Its fast
path (`tan_fast`) ends with the C's quotient of double-doubles and returns it
with a bound on the error of the whole computation, quotient included, so the
fast path is not copied: the directed modes call it unchanged, in
round-to-nearest arithmetic (the arithmetic that bound was proved for), and
replace only the C's test `left == right` with `decide` (the shared test of
`sin` and `cos`, called with the absolute value of the bound). The accurate
path is integer arithmetic including its division (`div_dint`), so it needs
no emulation either; its last operations, `dint_tod` (a sum of the 53 upper
bits and a small double for the round and sticky bits, and a product by a power
of two) and the two sums of its table of exceptions, are `round_sum::<R>` and
`round_product::<R>`. The first exception (0x1.dffffffffff1fp-22) reaches the table in
round-to-nearest only: in a directed mode its tangent is far from every double
and the fast path decides it. The second (0x1.dfffffffffc7cp-21, a tangent
2^-146 below a double) reaches it in the directed modes only: to nearest the
fast path decides it, and in a directed mode it cannot. For |x| <= 0x1.d12ed0af1a27ep-27 the C computes
`fma(x, 0x1p-54, x)`, which is `round_fma::<R>(x, 0x1p-54, x)` here, exact for
every argument (the helper has its own edge path below 2^-969): `x` or the double
next to it away from zero.

`atan`, `asin` and `acos` keep the fast path in round-to-nearest and make the
C's rounding test (`ub` and `lb`, two sums each, rounded in the mode) the mode's:
the shared `round_pair_scaled` where its interval is symmetric (the central range
of `atan`, the tests of `asin` and `acos`), then the C's own sums, each a
`round_sum::<R>`, where it declines; the small range of `atan` has the ends
`f + 0x1.6p-50 f` and `f - 0x1.6p-51 f`, which are not symmetric about `f`, so it
always runs the C's own sums. The sums at the ends of the range (`atan` of a huge
argument, `asin(+-1)`, `acos(-1)`) and the tiny arguments of `atan` and `asin`
(`fma(-2^-54, x, x)`, `fma(2^-55, x, x)`: `round_fma::<R>`) are rounded in the
mode. The accurate paths are not run in round-to-nearest: every operation of them
(sums, products, fused multiply-adds, the divisions, the square root) is rounded in
the mode, as the C's are under `fesetround`, with `round_sum`, `round_product`,
`round_fma`, `round_div` (new: the quotient from integers, exactly) and `sqrt` and
the double-double helpers of `src/rounding/dd.rs`. The reason is a finding of the
oracle: `asin`'s accurate path to nearest, with only its last sum in the mode, gave a
zero tail (a double-double sum that cancels exactly) for six arguments whose arc
sine is within 2^-52 units in the last place of a double, and so the wrong result
in a directed mode; the C's directed arithmetic keeps the tail and its sign, and
MPFR agrees with the C on all six (`mpfr-dir`, 53 bits, `src/asin/modes/tests.rs`).

`erf` and `erfc` keep their fast paths in round-to-nearest arithmetic and replace
the C's test with `decide`. For `erf` the C's bound `err` is relative and the test
is `u + fma(err, -u, v)` against `u + fma(err, u, v)`; the bound given to `decide`
is `|u| * err * (1 + 2^-48)`, which is above the C's whatever the roundings of the
products (the tail `v` is far below 2^-48 |u|). For `erfc` the bound is the C's own
absolute `err`. Their accurate paths are not plain: the C runs them under the
caller's rounding mode, and where the exact value is within the accuracy of the
path of a double (about 2^-100 relative, less after the cancellation of 1 - erf(x))
only the C's own directed arithmetic puts the result on the right side. The oracle
found one such argument in `erfc` (x = 0x1.7e7a3b51e09b1p+0, upward: the value is 2^-50 of
a gap above a double, MPFR), where an accurate path computed in round-to-nearest
arithmetic and rounded exactly at the end gave the double below. So the accurate
paths of both (`cr_erf_accurate`, the `erfc` branches, `exp_accurate`, the asymptotic
evaluation) are generic over the mode, every operation `round_sum`, `round_product`
or `round_fma` (and `a_mul_in` of `src/rounding/a_mul.rs` and `fasttwosum` of
`src/rounding/dd.rs` for the C's error-free transformations, `round_div` for its `1.0 / x`),
which compile to the plain operations in round-to-nearest. The C's operations
before the fast path are the C's in the mode too: for `erf` the saturation
`os - 0x1p-54 * os` beyond 0x1.7afb48dc96626p+2 and the tiny range (|x| < 2^-61,
a tentative product, a double-double product and a residual, ending with a fused
multiply-add in the mode); for `erfc` `2.0 - 0x1p-54`, `fma(-x, 0x1p-54, 1.0)` and
`0x1p-1074 * 0.25`. In the subnormal range of `erfc` (x from 0x1.a8b12fc6e4892p+4)
the C's "special rounding" (the sum, the scaling by 2^e and a correction, each in the
mode) is reproduced operation by operation, and a unit test compares it with the
exact rounding of `(h + l) 2^e`. Upstream corrected the sign of the low term
for -0x1.b71f3a10691d9p-37, so the same directed rounding check now applies
to every row of the exception tables.

For `pow`, the accurate phases are integer arithmetic, so only the conversions
to a double depend on the mode (`dint_tod`, `qint_tod`, the exact cases of
`exact_pow` with its integer-to-double conversion and its scaling by a power of
two, the square and the square root of `y == 2` and `y == 0.5`); they use the
helpers of `src/rounding/scale.rs`, which round an exact integer once, in the
mode, including the subnormal range where the products of `src/rounding.rs` are
not exact. The fast path decides its rounding test in the mode with
`round_pair` (the mirrored mode for a negative result), and `pow_with` is
CORE-MATH's `cr_pow` bit for bit, with the approximation where its last phase
cannot decide (no known input) as `pow`. `pow` and `try_pow` have their own copy of the body, so that
their machine code is what it was.

For `atan2`, `atan2_with::<R>(y, x)` is `cr_atan2` in the mode. Its fast path is
round-to-nearest arithmetic, with the two rounding tests (after the first stage
and after the second) made in the mode: to nearest the C's own, in a directed
mode `decide` (the same helper as `sin`, `cos` and `tan`: the result of the mode
where the sum is further than `eps` from a double, which the angle never is).
The `eps` of the first stage is CORE-MATH's own measurement (1.1e10 pairs, in
the round-up mode), not a proof, so there the match with the C rests on their
bound. The accurate path is integer arithmetic, and the mode enters it in the
conversion to a double (`tint_tod`: the fused multiply-add of the significand
and its rounding term, the final product, which rounds for a subnormal result,
and the overflow and underflow returns), in the sums of the two parts of a multiple
of pi (the zeros and the infinities, and the quotient that underflows), in the
tiny exact quotients (`t - 2^-54 t`), in the answer of the exceptional cases (the
C's `y / x`, rounded in the mode: `src/atan2/quotient.rs`, from the quotient to
nearest and the sign of its error), and in the first approximation of 1/a of its
division (`1.0 / a`). A unit test checks the seed through the low bits of the
first Newton step. The exception lookup scales both arguments by 2^64 when
`y` is subnormal and requires positive `x`. The tests compare 87,572 input
pairs against C and MPFR in all four modes. Every pair must be decided.

Where CORE-MATH's C is wrong, the port is right. The comparison with the C
accepts a difference only when MPFR (the test-only program `tests/mpfr/pow.c`)
gives the port's result and flags and not the C's; it counts such inputs by
class on the line it prints (`c_wrong_result`, `c_wrong_flags` and, by flag,
`c_extra_overflow`, `c_missing_inexact`, and so on) and the counts must be
those of `tests/oracle/deviations.txt`, so that a new deviation, or one that
upstream fixes, fails the check until it is reviewed. At the pin there is
none. Until revision b438e5e4 `pow` had one wrong result, `pow(-2^-1024, -1)`
in the upward and downward modes (the C returned -inf and -DBL_MAX the wrong
way round), and flags that differed in round-to-nearest too (the next
section); this port reported them (`docs/plan_context/pow-upstream-report.md`
describes each, with a reproducer, MPFR's answer and the line of the C that
caused it), and CORE-MATH fixed them with the patch the report proposed.

`acosh`, `asinh` and `atanh` come with all four modes (`acosh_with::<R>`,
`asinh_with::<R>`, `atanh_with::<R>`) and their status. Each splits its plain
function into the fast path up to the C's test (`approximate`, one body that
the plain and the directed functions share) and the accurate paths, which stay
in round-to-nearest up to their last sum (CORE-MATH's bounds are stated for
that arithmetic; the port's answers in the directed modes rest on them, and
the oracle compares them with the C in every mode). The mode decides: the test
of the fast path (`round_pair_scaled` with the C's own test of `round_sum`s
where it declines), the C's
`eps` where it is itself computed in the mode (a difference in `acosh`, a
product in `asinh`, an expression in `atanh`), the last sum of each accurate
path and of the table of exceptional cases, the argument of the index of the
accurate path (a product and a sum in the mode), and the tiny range, which is
the C's `fma(-2^-60, x, x)` (`asinh`) or `fma(x, 2^-55, x)` (`atanh`) decided by
`round_fma`. `acosh(1)` is +0 in every mode.

`sinpi`, `cospi` and `tanpi` (sin, cos and tan of pi x) come with all four modes
(`sinpi_with::<R>`, `cospi_with::<R>`, `tanpi_with::<R>`) and with their status
(`sinpi_status::<R>` and so on). Their reduction is exact (x mod 2 needs no
Payne-Hanek), so many results are exact: `sinpi` of an integer is a zero with
the sign of the argument and of `n + 1/2` is +-1, `cospi` of an integer is +-1
and of `n + 1/2` is +0, `tanpi` of an integer is a zero, of `n + 1/2` an
infinity (division by zero, not overflow) and of `n + 1/4` is +-1; none of those
raises inexact, and every other finite argument does. The fast paths decide
with `decide` (`src/sinpi/mod.rs`): the C's own test in round-to-nearest, and in
a directed mode the same test of `round_pair_scaled` formed with fused
multiply-adds, with a split of the sum into its nearest double and its error
where that declines. The accurate paths are another matter:
CORE-MATH's `as_sinpi_refine` and its siblings do their double-double arithmetic
in the caller's mode, and for the few arguments whose result lies within about
2^-100 of a double (two of the worst cases of `cospi`) the C's answer depends on
each operation having been rounded in that mode. So the accurate paths of the
three functions can do each operation in the mode, with the helpers (`add`,
`sub`, `mul`, `fm`, `div`), which are plain operations in round-to-nearest; but
they run first in round-to-nearest (2.3% of the arguments of `sinpi` and
`cospi` reach them), and the helpers only where the result is within 2^-80 of a
double (`settled`), which the pair in round-to-nearest cannot tell from the
C's. The tiny
subnormal arguments of `sinpi` and `tanpi`, whose products are below the helpers'
2^-969, are rounded onto the subnormal grid with exact comparisons
(`round_to_grid`). `tests/mpfr/trigpi.c` is a test-only MPFR program (4.2 or
later) that rounds the three functions in each mode: the reference for any
difference between the port and the C.

`atanpi`, `asinpi`, `acospi` and `atan2pi` (atan, asin, acos and atan2 divided by
pi) come with all four modes (`atanpi_with::<R>` and so on) and their status
(`atanpi_status::<R>` and so on). The exact results raise no flag, as IEEE 754
lists them: `asinpi(+-1)` is +-1/2, `acospi(1)` is +0 and `acospi(-1)` is 1,
`atanpi(+-inf)` is +-1/2, and `atan2pi` is exact at the zeros, the infinities
and where |y| = |x| (+-1/4, +-3/4); every other finite argument is inexact, and
a result below 2^-1022 also raises underflow. `atanpi`, `acospi` and `atan2pi`
decide the directed modes with the shared `decide` (`src/rounding/decide.rs`) and
keep round-to-nearest arithmetic in their fast paths (resting on CORE-MATH's
error bounds); the floating-point accurate paths of `atanpi` and `acospi`, and
the tiny-argument results of `atanpi` and `asinpi`, run every operation of the C
in the mode (`round_sum`, `round_product`, `round_fma`, `round_div`). `asinpi` is different: its C is pure 128-bit integer arithmetic and
reads the rounding mode itself, so the port maps the mode to `R::MODE` and
translates it operation for operation. `atan2pi` shares the 192-bit
integer-pair arithmetic of `atan2` (`tint.rs`, with `tint_tod` ending in a fused
multiply-add of the mode and a product that rounds the subnormal results); its fast path
uses the same test as `atanpi`.
Upstream corrected the `asinpi` generic exception for tiny arguments
and the `atan2pi` underflow flags. The original reports are in
`docs/plan_context/asinpi-upstream-report.md` and
`docs/plan_context/atan2pi-upstream-report.md`. The comparisons require
zero deviations in `tests/oracle/deviations.txt`. None of the four has a
`try_` form. The sources of
`atanpi`, `asinpi` and `acospi` contain no `exit`; that of `atan2pi` has one, in
`tint_tod`, and the oracle's run met no give-up on any row of its input set
(`aborts=0`), so no input is known to reach it. `atan2pi_status` returns
`Result<(f64, Status), RoundingUnproven>` for that path and `atan2pi` the closest
result.

`hypot` (two arguments: `hypot_with::<R>(x, y)`) has no table: its fast path
is the C's double-double square root in round-to-nearest, whose sum is rounded
in the mode where `round_pair_scaled` settles it (the sum `th + tl`, farther
than 2^-99 `th` from every double) and by the C's own test, each operation
rounded in the mode, where it does not; and the exact integer path (`src/hypot/accurate.rs`: `as_hypot_hard`
and, for two subnormal arguments, `as_hypot_denorm`) takes the mode as a type
where the C reads `1.0 + 0x1p-54` for the hardware mode. A result that the C's
own test sends there goes to the exact path (in a directed mode the midpoints
too), and the exact path is also held, by unit tests, to
exact 128-bit integer arithmetic in every mode, including the roots just under a
power of two that the oracle's inputs rarely reach. A second argument more than
27 binades below the first gives the first, or the double after it upward
(`far`; tests/proofs/hypot_far_*.smt2 prove it equal to the C's fused
multiply-add in each directed mode). Two NaN arguments give `quieted_of_two`
of them; an infinity beside a quiet NaN gives `+inf`.

`exp2m1` (`exp2m1_with::<R>(x)`) keeps the C's fast path (a table of 2^(i/64) and a
polynomial) in round-to-nearest, and tests the rounding in the mode with the pair of
`round_pair_scaled` and then the C's own sums. The cold accurate path and the
small-argument path (`src/exp2m1/small.rs`, for |x| up to 2^-51 and the subnormals) do each
operation in the mode, its fused multiply-adds being `round_fma`, exact for every operand
(its integer path takes the products below 2^-969). The tables of exceptional arguments are
the C's (generated).

`exp10m1` (`exp10m1_with::<R>(x)`) is built like `exp2m1`: the C's fast path in
round-to-nearest with the test made in the mode, the accurate path and the small-argument
path (`src/exp10m1/small.rs`) with every operation rounded in the mode, and the C's tables of
exceptional arguments, among them two subnormal arguments of the C's special code whose
products are `round_fma` of the mode.

`sincos` returns the pair `(sin x, cos x)` (`sincos_with::<R>(x)`, as the C writes
the two results through pointers). It is its own translation of `sincos.c`, not a call of `sin`
and `cos`, and a unit test holds both of its results to the port's own `sin_with` and `cos` on
every range of the function. The fast path stays in round-to-nearest with the test made in
the mode (the C's own test after `round_pair_scaled`); the accurate path is integer
arithmetic and only the last conversion (`u128_tod`), the small-argument path of the sine and the
table of exceptions of the cosine take the mode, and the tiny range (|x| < 2^-27) is
a closed form that tests/proofs/sincos_tiny_*.smt2 prove equal to the C's two fused
multiply-adds in each directed mode. The oracle prints two results per input
(`FUNCTION1P` in `tests/oracle/oracle.c`) and compares each.

`tgamma` (the gamma function) comes with all four modes (`tgamma_with::<R>`) and its
status (`tgamma_status::<R>`). Its C cannot give up (the table of exceptions returns the
approximation when the argument is not in it), so it has no `try_` form. Its fast paths
keep their round-to-nearest arithmetic and decide with the C's own test in round-to-nearest and, in a directed mode, with the
shared `rounding::decide` (`round_pair_scaled`, then an exact split of the sum). Its accurate path ran for 641 of 4,000,000 random arguments in [-20, 20] (one run, in round-to-nearest) and does
every operation in the mode, through `F<R>` (`src/modefloat.rs`): a double whose operators
are the C's `+`, `-`, `*`, `/` and fused multiply-add under `fesetround`, so that the
translation keeps the C's expressions. The C reads the mode there (constant sums that
the code uses to correct its product recurrence), and a control that drops that probe
makes the downward comparison with the C fail. `F<R>` is only operator syntax over the shared helpers
(`round_sum`, `round_product`, `round_div`, `round_fma`), each exact for every operand, tiny products
and quotients included (see `docs/plan_context/gamma.md`). The overflow (about 171.62 and up), the poles (|x| < 2^-112,
with 2^-1024 and the exact powers of two), the integers (the factorial, a double-double
product summed in the mode) and the underflow of -184 and below use the helpers.

`lgamma` (the logarithm of the absolute value of the gamma function) comes with all four modes
(`lgamma_with::<R>`) and its status (`lgamma_status::<R>`); its C cannot give up either, so it has
no `try_` form. Its fast paths (the logarithm for |x| < 1/2, a piecewise polynomial up to 8.3 and
the asymptotic expansion beyond, with the reflection formula for a negative argument) stay in
round-to-nearest and decide as `tgamma` does; its accurate path
(`as_lgamma_accurate`, with its triple-double logarithm, sine and asymptotic expansion, and its
expansions around the roots of lgamma at the negative arguments) does every operation in the mode
through `F<R>` (`src/modefloat.rs`), including the C's runtime probe of the mode
(`1 + 2^-54 == 1 - 2^-54`). `lgamma(1)` and `lgamma(2)` are +0 in every mode, `lgamma(0)` and
of a negative integer are +inf, and the overflow limit and the two arguments just below it are
the C's, decided in the mode. CORE-MATH's `cr_lgamma` also stores the sign of the gamma function in
`signgam`. Use `lgamma_r(x)` for `(ln(|Γ(x)|), sign)`, `lgamma_r_with::<R>(x)`
to choose a mode, or `lgamma_r_status::<R>(x)` for `((value, sign), flags)`.
The sign is an `i32` returned directly, with no shared state. For example,
`lgamma_r(-0.5).1` is -1 and `lgamma_r(-1.5).1` is +1. At poles and nonfinite
inputs the sign follows the convention documented on `lgamma_r`. The test
compares it with the C's `signgam` in every mode.

## Exception status

`NAME_status::<R>(x)`, for the functions whose row in the coverage table has a
`_status` form, returns `(f64, Status)`: the bits of `NAME_with::<R>(x)` and
the IEEE 754 exception flags (invalid, division by zero, overflow, underflow,
inexact) that IEEE 754 requires, which are those CORE-MATH's `cr_NAME` raises
under `fesetround` of the mode.
A function whose C can give up returns `Result<(f64, Status), RoundingUnproven>`
instead (`pow_status`). A `Status` is a set of the five flags (`Status::NONE`, `INVALID`,
`DIVIDE_BY_ZERO`, `OVERFLOW`, `UNDERFLOW`, `INEXACT`; `contains`, `is_empty`,
and `|` to accumulate across calls the way the sticky hardware flags do). It
carries nothing else: errno belongs to the C ABI layer planned for later,
which derives it from the flags.

`tgamma_status` raises division by zero for `+-0`, invalid for -inf, a negative integer and
a signaling NaN, nothing for +inf and for the positive integers up to 23 (their factorials
`(n-1)!` are doubles), and inexact for every other argument. It overflows (with inexact) from
`x = 0x1.573fae561f648p+7` in every mode, and for |x| < 2^-1024 and -2^-1024; for +2^-1024
the result `2^1024 - 0.577` rounds to infinity (overflow) to nearest and upward and to the
largest double (no overflow) downward and toward zero. A negative non-integer underflows
(with inexact) when its result is subnormal or zero, from about -170.6 down.

`lgamma_status` raises division by zero for `+-0` and for a negative integer (the huge negative
arguments are integers), invalid for a signaling NaN, nothing for +-inf, `lgamma(1)` and
`lgamma(2)` (exact), overflow with inexact from the first argument above the two arguments where
the C returns a finite value, in every mode, and inexact for every other argument. The C raised
no underflow on any input of the comparison.

`cbrt_status` raises nothing for a zero, an infinity, a quiet NaN or a perfect
cube (the C restores the flags it raised, so a perfect cube is exact in every
mode), invalid for a signaling NaN, and inexact for every other argument.
`rsqrt_status` raises division by zero for `+-0`, invalid for a negative
argument and a signaling NaN, nothing for `+inf` and the powers of 4, and
inexact for the rest. `log1p_status` raises division by zero for -1, invalid
below -1 and for a signaling NaN, nothing for `+-0` and `+inf`, and inexact for
the rest, with underflow for |x| < 2^-1022 (and for +2^-1022 where the mode
steps below `x`).

`acosh_status` raises invalid below 1 (the zeros and -inf included) and for a
signaling NaN, nothing for 1 and `+inf`, and inexact for the rest; `asinh_status`
nothing for the zeros and the infinities and inexact for the rest, with
underflow for |x| < 2^-1022 (and for 2^-1022 where the mode rounds the
magnitude down: the result is just below |x|); `atanh_status` division by zero
for +-1, invalid beyond 1 (the infinities included) and for a signaling NaN,
nothing for the zeros, and inexact for the rest, with underflow for every
nonzero |x| < 2^-1022 (the result is just beyond |x|, and with an unbounded
exponent range it is below 2^-1022 even where the mode rounds the largest
subnormal up to 2^-1022). None of the three can overflow.

`log2p1_status` and `log10p1_status` raise division by zero for -1, invalid
below -1 and for a signaling NaN, nothing for `+-0`, `+inf` and the exact
results (`log2p1`: `2^n - 1` and `2^-k - 1`; `log10p1`: `10^n - 1` for n up to
15), and inexact for the rest. Their underflow is IEEE 754's tininess after
rounding to 53 bits with an unbounded exponent, which differs from "the result
is below 2^-1022" at the least normal: for `log2p1` at `0x0.b17217f7d1cf7p-1022`
the exact result is 2^-1022 minus 0.872 of the least subnormal, so upward
returns 2^-1022 and raises underflow, and for `log10p1` at
`0x1.26bb1bbb55515p-1021` round-to-nearest returns 2^-1022 and raises it while
upward returns the same and does not. MPFR and the C's own comment agree; the
tables `tests/support/log2p1_status.txt` and `log10p1_status.txt` hold both.

`hypot_status::<R>(x, y)` raises invalid for a signaling NaN in either
argument (even beside an infinity, whose result is otherwise +inf and silent),
nothing for a zero argument, an infinity, and a result that is a double (the
Pythagorean pairs, subnormal ones included), and inexact for every other result,
with overflow beyond the largest double (`hypot(MAX, 1)` only upward, where the
result is infinity) and underflow for two subnormal arguments whose result
rounded to 53 bits with an unbounded exponent is below 2^-1022
(`tests/support/hypot_status.txt`; the C's flags are IEEE 754's on every input
of the oracle).

`exp2m1_status::<R>(x)` raises invalid for a signaling NaN, nothing for a
zero, an infinity and the integers from -53 to 53 (whose 2^n - 1 is a double), and inexact
for every other argument; overflow above 1024, and at 1024 only to nearest and upward
(downward and toward zero return the largest double, inexact only); underflow when the
result, rounded to 53 bits with an unbounded exponent, is below 2^-1022
(`tests/support/exp2m1_status.txt`; the C's flags are IEEE 754's on every input of the oracle).

`exp10m1_status::<R>(x)` raises invalid for a signaling NaN, nothing for a
zero, an infinity and the integers from 1 to 15 (whose 10^n - 1 is a double), and inexact for
every other argument; overflow above 0x1.34413509f79fep+8 (the same in all four modes); underflow
for an argument up to 0x1.bcb7b1526e50cp-1024 in magnitude, and when the result is below 2^-1022
(`tests/support/exp10m1_status.txt`; the C's flags are IEEE 754's on every input of the oracle).

`sincos_status::<R>(x)` returns the pair with the union of the flags of the call, as
one `fetestexcept` after `cr_sincos` reads them: invalid for an infinity or a signaling NaN (both
results NaN), nothing for a zero, and inexact for every other argument (sin and cos are
transcendental there), with underflow when the sine is subnormal
(`tests/support/sincos_status.txt`; the C's flags are IEEE 754's on every input of the oracle).

`log2_status` and `log10_status` are `log_status` with the exact cases above:
nothing for a positive power of two (`log2`; subnormal ones included) or for
10^n with n up to 22 (`log10`), and for `+inf`, and inexact for every other
positive finite argument.

`log_status` raises division by zero for `log(+-0)`, invalid for a negative
argument, `-inf` and a signaling NaN, nothing for `log(1)`, `log(+inf)` and a
quiet NaN, and inexact for every other positive finite argument, whose
logarithm is transcendental; it never overflows or underflows.

The flags are computed, never read from hardware. LLVM treats floating-point
operations as free of side effects, so it folds, moves and drops them, and the
hardware flags after Rust code say nothing reliable (and WebAssembly has
none). `exp_status` decides each flag where the C raises it: inexact because
exp(x) is transcendental for a nonzero finite x (so never exact, in any mode),
overflow from the threshold above which exp(x) exceeds 2^1024, underflow from
the rounded result, invalid for a signaling NaN, and none for the exact cases
(`exp(+-0)`, `exp(+-inf)`, a quiet NaN). `exp2_status` and `exp10_status` also have exact
results, and raise no flag for them: 2^n for an integer n from -1074 to 1023 (a subnormal result
that is exact is not an underflow) and 10^n for the integers 0 to 22. `expm1_status` is
exact only for the zeros and the infinities; for a tiny argument the result is the argument or its
neighbor toward zero, decided exactly in each mode (`src/expm1/mod.rs`, `tiny`). `sin_status` raises inexact for every nonzero finite
argument (a sine of one is never exact), invalid for an infinity or a
signaling NaN, underflow for a subnormal result, and never overflow or
division by zero. `cos_status` is the same without the underflow (and with
no flag for the zeros, whose cosine is exactly 1). `tan_status` has `sin_status`'s
flags with the underflow decided from the argument (every nonzero subnormal
argument, and no other: the result is `x` or the double beyond it, which is tiny
after rounding even where the mode rounds the largest subnormal up to 2^-1022),
and never an overflow (no double is within 2^-60.888 of a multiple of pi/2, so
|tan(x)| < 2^61) or a division by zero. The result is the same on every
platform. `erf_status` and `erfc_status` raise inexact for every finite nonzero
argument (the saturated and the near-one results included), invalid for a signaling
NaN, nothing for the zeros and infinities; underflow for `erf` where the value is
below 2^-1022 after rounding (every subnormal argument below 0x1.c5bf891b4ef6ap-1023
in every mode, that argument itself unless the mode rounds away from zero) and for
`erfc` from 0x1.a8b12fc6e4892p+4 (MPFR, 3000 bits, places both
thresholds); never overflow or division by zero. `exp`, `exp_with`, `sin`, `sin_with`, `cos`, `cos_with`, `tan`, `tan_with`, `erf`, `erf_with`, `erfc` and `erfc_with` are untouched: they compile to the same machine
code as before the status existed (the status has a function of its own), and
a caller that ignores the flags pays nothing.

`cosh_status`, `sinh_status` and `tanh_status` raise inexact for every nonzero
finite argument (the results are transcendental), invalid for a signaling NaN,
and nothing for the zeros, the infinities and a quiet NaN. `cosh` and `sinh`
overflow, in every mode, from the double after 0x1.633ce8fb9f87dp+9 (the last
argument whose result is below 2^1024: MPFR puts it 7.9e-14 below, and the next
double 3.5e-14 above, so no mode rounds either across the largest double);
`sinh` underflows for every nonzero subnormal argument and no other, `tanh` when
its result is below 2^-1022 (so also for 2^-1022 itself in the modes that round
toward zero), and `cosh` never; `tanh` never overflows. The directed modes of
`cosh`, `sinh` and `tanh` keep the fast path in round-to-nearest, as `exp`'s
do, and make the C's rounding tests and every operation of its accurate paths
the mode's (`src/hyperbolic.rs`, `src/tanh/accurate.rs`), the tanh division
included (`round_quotient`); the rounding test of the large-argument branch of
`tanh` is the C's two nested differences, computed with `round_sum` each time.

`atan2_status::<R>(y, x)` returns the same `Result<(f64, Status), RoundingUnproven>`.
It raises inexact for every result but the zeros of `atan2(+-0, x > 0)` and
`atan2(y, +inf)` (the angle of two nonzero finite numbers is transcendental, and
a multiple of pi is not a double), invalid for a signaling NaN in either argument,
and underflow where the result rounded with an unbounded exponent range is below
2^-1022: for a result below 2^-1022, and for a result of exactly 2^-1022 that the
mode rounded up from below, which is decided by comparing `|y / x|` exactly (in
integers) with the threshold of the mode (the angle is just under the quotient).
The fast path now scales at 2^-917. This fixes the spurious underflow
reported in `docs/plan_context/atan2-upstream-report.md`.

`pow_status::<R>(x, y)` returns `Result<(f64, Status), RoundingUnproven>`: the
same, with the error where the C gives up. Its flags are IEEE 754's, computed
by the port rather than by following the C's flag handling. Until revision
b438e5e4 CORE-MATH's were not, on a few inputs (the table of flags,
`tests/support/pow_status.txt`, keeps a row for each kind): its `is_exact`
took the bit count of the odd part of x where it meant that of x^y, so an
overflowing power such as `(3 * 2^30)^33` looked exact and raised nothing, and
its product `y * e` raised overflow for a subnormal power of two to a huge
power; a subnormal result computed by the integer phases raised underflow
without inexact; and the first phase raised a spurious underflow for some
results near 2^-945, in the directed modes. The C at the pin agrees with the
table (`#! c_differs` would list a mode in which it does not). `pow_status`
raises what IEEE 754 requires: inexact for
every result that is not exact, overflow and underflow with it where the
result rounded with an unbounded exponent range is out of range, nothing for
an exact result. `pow(NaN, sNaN)` is invalid, as the C's comparison with zero
makes it.

Underflow follows CORE-MATH and the x86-64 convention, "tininess after
rounding": it is signaled when the result rounded to 53 bits as if the
exponent range were unbounded is below 2^-1022, and the result is inexact. An
exact result never signals underflow (IEEE 754-2019's default handling). A
result that rounds up to exactly 2^-1022 from below signals no underflow
either, although aarch64 hardware, which detects tininess before rounding,
would raise it; the status here is computed, so it does not depend on the
platform. (No argument of `exp` has such a result: the doubles on either side of
-1022 ln 2 give 0x1.00000000007cp-1022 and 0x0.ffffffffffe7cp-1022. For `sin`,
2^-1022 itself is the case: its sine is just below it, so it rounds to 2^-1022,
without underflow, to nearest and away from zero, and to the double below it,
with underflow, toward zero; `tests/support/sin_status.txt` has those rows.)
The converse happens in `expm1`: for the largest subnormal, 0x0.fffffffffffffp-1022, rounding upward
returns 2^-1022 exactly (the exact value is a hair above the argument), but the exact value
rounded to 53 bits with an unbounded exponent is still below 2^-1022, so the call is tiny after
rounding and signals underflow, as the C's hardware does (`tests/support/expm1_status.txt`).
No argument of `exp2` or `exp10` has a result that rounds up to 2^-1022 from below either (the
doubles around -1022 give 2^-1022 (1 - 8e-14) for `exp2`, and around -307.65 the relative
distances are 6.3e-15 and 1.2e-13 for `exp10`).

The oracle checks the flags against the C's. `oracle evalf` runs the C in each
rounding mode with `feclearexcept` before each call and `fetestexcept` after
it, and the port's result and flags must equal the C's on every input of the
rounding-mode comparison (about 13.7 million per mode: the worst cases, the
special values, random inputs), in the run with the FMA instruction and in the
run with `libm::fma` (`oracle-compare-status` lines, with a digest that includes
the flags). Neither side is taken on trust: a table of the flags IEEE 754
requires, one per function (`tests/support/NAME_status.txt`: zeros, infinities, quiet and
signaling NaNs, the overflow and underflow thresholds and their neighbors,
for all four modes), written by hand and independent of both, holds the C
(in the oracle) and the port (`tests/status_tables.rs`). The check has controls
that change one flag decision in each function's `src/NAME/status.rs`, one row of the table,
and the oracle's reading of the flags, and requires each to fail.

## NaN results

Correct rounding fixes the bits of every numeric result; IEEE 754 leaves a
NaN's sign and payload open, and chips differ (x86-64's default NaN is
negative, AArch64's positive; RISC-V returns one canonical NaN for every NaN
an operation produces). Every function here returns the same NaN bits on
every platform, in every rounding mode:

- an invalid operation (an argument outside the domain, such as `log(-1)`
  or `acos(2)`, or an infinity where the function has no limit, such as
  `sin(inf)`) returns the positive quiet NaN with zero payload,
  `0x7ff8000000000000`, the default NaN of AArch64;
- a NaN argument returns itself with its quiet bit set, its sign and payload
  kept, as IEEE 754-2019 (6.2.3) recommends;
- of two NaN arguments (`atan2`, `pow`), which IEEE 754 leaves open, a
  signaling NaN before a quiet one, else the first, quieted: the order of
  AArch64.

Where IEEE 754 gives a number for a NaN argument (`pow(NaN, 0) = 1`,
`pow(1, NaN) = 1` for a quiet NaN), the number.

The binary32 and binary16 functions follow the same rules on the bits of their
formats: the default NaN is `0x7fc00000` and `0x7e00`, and a NaN argument keeps its sign and
payload with the quiet bit set (`0x00400000` and `0x0200`).

The NaNs are built from bits in `src/nan.rs` (Rust fixes the bits of no NaN
that arithmetic produces, nor those of `f64::NAN`). CORE-MATH's C returns
`0.0 / 0.0` or `x - x` for an invalid operation and `x + x` for a NaN
argument, whose bits are the target's: on x86-64 `log(-1)` is
`0xfff8000000000000` there, and `sin` drops a NaN's payload. Of two NaNs,
its `pow` returns `x + x` whatever `y` is, and its `atan2` returns
`y0 + x0`, whose NaN the chip picks (on x86-64, `y0` even when `x0` is
signaling). The oracle, which takes any NaN for any NaN when it compares the
port with the C, also requires every NaN the port returns to have exactly
these bits, on every input of every function and mode; controls change the
default NaN's sign, drop a payload, return a negative NaN for `cos(-inf)`,
take the first of two NaNs before a signaling one or the second of two, and
require each to fail.

## binary32

The functions of CORE-MATH's `src/binary32` are exported under the C's names
(`expf`, `logf`, `sinf`, ...), each with `NAMEf_with::<R>` for the four rounding
modes and `NAMEf_status::<R>` for the exception flags, as the binary64 ones are,
taking and returning `f32`. The coverage table lists the available functions.
For two-argument functions, the arguments follow the C order.

The C of a binary32 function computes in `double` (and, in a few branches, in
`float`) and converts the result to `float`, all under the rounding mode the
caller set with `fesetround`: every operation of it is directed in a directed
mode, and so is the conversion. The port does the conversion exactly in the mode
(`to_f32::<R>` in `src/rounding/single.rs`: overflow, the subnormal range, ties),
emulates the float operations of the C in the mode (`mul32`, `add32`, `fma32`),
and emulates mode-sensitive double operations in the requested mode. Any
shortcut needs a proof, even for a function of one argument. As an additional
check, `tools/exhaustive32/run.sh` compares all 2^32 inputs of a univariate
function in each mode, including flags and both FMA builds. See
`docs/plan_context/binary32.md` for the campaign and the pilot results.

A NaN result is the positive quiet NaN
with zero payload, `0x7fc00000`, for an invalid operation, and a NaN argument
returned with its quiet bit set (`src/nan.rs`). `tests/oracle32` compares the
ports with the C in each mode and with flags on special and random inputs, as
`tests/oracle` does for binary64 (CORE-MATH has no worst-case file for these
functions), and `./bm32` times them against the C.

## binary16

The `f16` Cargo feature enables the nightly Rust type of the same name.
The default build does not need this feature. The coverage table lists
available functions. Each has a plain form, a `_with::<R>` form and a
`_status::<R>` form. Arguments and results use Rust's `f16` type.

The port follows each rounded operation in the C code, including the
final conversion from binary32 to binary16. For each registered function,
`./test` checks all 65,536 inputs in all four modes against both C and
MPFR, with hardware FMA and libm. It checks each exception flag. A
separate check enforces the Rust NaN payload rule in `src/nan.rs`.
See [the binary16 design](docs/plan_context/binary16.md) for details.

For `rsqrtf16`, Rust follows MPFR on 513 inputs where the pinned C
reports different flags in every mode. Rust reports division by zero
for negative zero and leaves invalid clear for all 512 negative quiet
NaNs. The [reciprocal square root report](docs/plan_context/rsqrtf16-upstream-report.md)
includes a standalone C reproducer and a proposed fix.

## Proofs

Where the port's correctness rests on reasoning of its own, a rounding
decision that is not the C's operation emulated exactly, that reasoning is a
lemma in `tests/proofs`. A lemma is an SMT-LIB file in the floating-point
theory (`QF_BVFP`, which models binary64 bit for bit, the four rounding modes
and the reinterpretation of a double's bits): it restates the code, states
the conditions, and asserts the negation of the claim, and two solvers,
Bitwuzla and cvc5, must both answer `unsat`. The flake's `checks.proofs`
(part of `./test`) also requires:

- each lemma to be in a form whose definitions hold for every input
  (`tests/proofs/form.lua`). An `unsat` says nothing of inputs that the
  definitions themselves exclude: an assertion such as "k is the length of x",
  which no k meets for some x, would drop those x from the query without a
  word. So before its claim a lemma may only declare its arguments, define
  functions of what it has declared, and bind a helper constant to the bits
  of a double, which some value always meets (every value of SMT-LIB's
  binary64 sort is the decoding of some 64-bit vector); a value computed by a
  search, such as a count of leading zeros, is computed in the lemma, not
  described;
- each lemma's hypotheses, the conditions its claim assumes, to hold for some
  input (`sat`), so that no claim is true of nothing;
- each control (`tests/proofs/controls.nix`: a lemma with one condition
  dropped or one value changed) to be refuted (`sat`) by both solvers, so
  that no lemma holds for a reason it does not mean; every lemma has one.
  Other controls alter a lemma so that these checks must reject it;
- each line of `tests/proofs/vectors/` to agree with the lemma's definitions:
  the lines are what the Rust code computes on concrete arguments, which
  `src/proof_vectors.rs` holds to the code. At each line the definitions
  must give the code's values (`sat`) and nothing else (`unsat` with the
  values negated): the second alone would pass a line whose arguments the
  definitions excluded.

A lemma too hard to solve whole is split into pieces, conditions that each
make a query of their own; the check also proves that the pieces cover every
input and that each holds inputs the others do not. Each lemma, control and
vector family is a Nix step of its own (`tests/proofs/lemma.sh`,
`control.sh`, `vectors.sh`), built from the files it reads, so a change to
one lemma reruns only the steps that read it.

Each lemma names the source lines it restates (`; anchor FILE: TEXT`); the
check fails when one of them changes, until the lemma is reviewed
(`tests/proofs/anchors.sh`, the flake's `checks.anchors`). A fast path whose conditions
are not themselves proven checks them at run time and otherwise takes the
exact path.

What "proven" means here, and what it rests on:

- The solvers prove the lemma, and the lemma is a model of the code written
  by hand, not the code. The anchors and the vectors tie the two together;
  they are checks, not a proof that the model is faithful.
- The two solvers are not independent of each other: in the packages this
  project builds, both translate floating-point terms with the same library
  (SymFPU), so a fault there could pass both.
- A NaN is claimed only as a NaN where IEEE 754 gives one: SMT-LIB has a
  single NaN, and the compiler does not fix a computed NaN's sign or payload.
- A claim covers the inputs its hypotheses allow, and those are written in
  it; what each lemma's hypotheses are is said where the lemma is described.
  That its definitions hold for every input rests on the form check and on
  SMT-LIB's definition of its floating-point theory.
- The compiler's translation of the code into machine code is outside every
  lemma; the comparisons with the C and MPFR test it.

Proven so far, in that sense: the biased sums of `cbrt` and `rsqrt` (above,
under Rounding modes), and `round_sum` and `round_product` (a sum and a
product rounded in the mode) for every pair of doubles in each directed mode.
Proving them changed both:

- `round_sum` used TwoSum until 2026-12-09: with operands of opposite signs,
  one near the largest double, an intermediate overflowed and the result was
  one place off in every directed mode. It now uses Fast2Sum on the operands
  ordered by magnitude.
- `round_product` compared `fma(a, b, -s)` with zero, which is right only for
  products of at least 2^-969, a condition its callers had to meet (checked
  by debug assertions only, which the release builds the tests use leave
  out): below that the error can round to zero, and a product that underflows
  to zero was returned as zero. It now reads the sign bit of the `fma`, which
  IEEE 754 keeps when a nonzero value rounds to zero. Whether any caller
  passed it such a product is not shown; the comparisons with the C found no
  difference.

`round_sum_ordered`, a branchless sum for `cbrt` and `rsqrt` whose operands
had to meet a condition checked by debug assertions only, was retired on
2026-12-10: both now call `round_sum`.

`round_fma` also left conditions to its callers until 2026-12-10, and nothing
checked them in release builds: SMT queries found operands outside them that
it rounded wrongly (a product that overflows to nearest, products that round
to zero, subnormal products). It now checks them at run time and otherwise
takes `fma_edge`: the IEEE operation for an operand that is zero or not
finite, and otherwise exact integer arithmetic (`src/rounding/exact_fma.rs`),
which its tests check exhaustively against the exact value on three small
formats with the same code, and on sampled binary64 operands. Whether any
caller passed it such operands is not shown; the comparisons with the C found
no difference.

`round_div` (the quotient rounded in a directed mode, from integers) is
proven in part. Machine-checked, for each directed mode: a NaN, an infinite or
a zero operand gives the division to nearest, which is the division in every
mode (`round_div_special_*.smt2`, both solvers); the significand quotient `q`
of the integer division lies in [2^73, 2^127) and the exponent in
[-2300, 2200] (`round_div_range.smt2`, both solvers); `round_scaled` returns
the exact value `m 2^e` rounded once in the mode, with overflow and the
subnormal range (`round_scaled_*.smt2`, cvc5 alone: the specification needs a
binary format of 129 bits of precision, which Bitwuzla lacks); the rounding of
that value equals the rounding of the end of the quotient's cell `[q, q + 1) 2^E`
that the mode takes (`round_div_cell_*.smt2`, cvc5); and `round_div_*.smt2`
joins them by a chain whose glue a solver checks. Not machine-checked: that
the quotient lies in that cell and that the rounding of the cell's end is
the solvers' own `fp.div` for finite nonzero operands. Every route to it timed
out (the query for operands of 53 bits, a bracket by products, and one on the
reals), and an analog in half precision is proven in 234 s, which shows the
statement but not the double-precision case. That step rests on the unit
tests (`src/rounding/divide/tests.rs`: 400,000 pairs per mode against an
independent reference, and the edges) and on the vectors, which have the
solvers' division confirm the code's result at 524 lines per mode
(docs/plan_context/proofs.md).

`round_pair` has lemmas of its own (`round_pair_*.smt2`: where it gives
`Some(r)`, the C's test in the mode gives `r`). exp2's rounding step is proven
in the same way (`exp2_fast_*.smt2`). exp2 asks `round_pair` for its result at
`PAIR_EPS` (2^-62, the least eps `round_pair` takes), while the C's own test
uses the smaller `EPS` (0x1.fdp-63). Where `round_pair` gives `r` the C's test
at `EPS` gives `r`: the proof is the narrow form, from `round_pair`'s own lemma
alone, which confines `fh` to (1 + 2^-11, 2 - 2^-11) and `|fl|` to below about
2.441e-4, where both solvers prove the rest. The step for every pair of
doubles (`exp2_eps_*.smt2`: where the C's test passes at `PAIR_EPS` it passes
at `EPS` with the same result, in four pieces by the signs of `fh` and `fl`)
is kept as a fallback and an oracle, outside the default proof and `./test`:
a lemma carrying a line `; fallback: REASON` is left out of `checks.proofs`
(so out of `nix flake check` too), still held to its anchors
(`checks.anchors`), controls and vectors. Prove them with
`nix build --extra-experimental-features ca-derivations .#proofsFallback`
(hours: Bitwuzla took 2839 to 6569 s whole per mode, cvc5 9186 s toward zero
and did not finish the others in 4 hours). What this shows is the test on given
values: that the C reaches those values rests on CORE-MATH's error bounds, as
above.

Not yet proven, and argued only: the other rounding helpers
(`round_pair_scaled`, the scaling helpers, and `round_fma`,
whose integer path is checked as above); their proofs are under way. An
accurate path whose agreement with the C rested on an error bound that was
observed but not proven (`round_tail`, in exp, exp2, exp10 and expm1) was
removed: those paths run the C's operations in the mode.

The last step of every directed result (the neighbor of the nearest result, or the
result itself) is chosen without a branch (`src/rounding/step.rs`: a branch on the
sign of the rounding error is mispredicted about half the time, which made the
directed `sinf` more than thirty times slower than its C). `step_f64` and
`step_f32` state that selection equal, for every bit pattern and both conditions,
to the `if up { next_up } else if down { next_down } else { s }` that
`round_sum_*.smt2` and `round_product_*.smt2` model (both solvers, under a
second each).

## Translation conventions

A port follows the C operation for operation: same branch structure, same
operand order, same constants. Where the C is correctly rounded, so is the
port; do not simplify.

- **Layout.** One directory per function: `mod.rs` (helpers and fast path),
  `refine.rs` (accurate path; `accurate.rs` where the C calls it that),
  `tables.rs` and, if needed, `refine_tables.rs` or another file for a table of
  the accurate path (`accurate_tables.rs`, `log_tables.rs`); a header of the C
  that the function includes becomes a file of its own (`atan2/tint.rs` is
  `tint.h`). Each file maps to one C file. Keep files under 500 code lines (blank and
  comment lines do not count); split tables rather than bypass the limit.
- **Header.** Every file opens with CORE-MATH's copyright line and MIT notice,
  verbatim from the C file, then `ExNative translated this file into Rust from
  src/binary64/NAME/NAME.c of CORE-MATH at the pinned revision <rev>.`, then
  `// Source map: ...` naming each Rust item and the C function and line range
  it came from (`as_acos_refine is acos.c lines 292-431`). Upstream diffs are
  mapped to our files through these lines.
- **NOTICE.** The top-level `NOTICE` gathers every distinct copyright notice
  of the headers once, under the permission notice the files carrying it
  include, so that a program linking the crate can ship them from one file.
  It is generated (`tests/core-math/notices.sh --notice . > NOTICE`); `./test`
  fails when it differs from the headers, or when the package or the library's
  output leaves it out. It reproduces the headers as they are.
- **FMA.** `src/fma.rs` has the only fused multiply-add: `f64::mul_add` where
  the target has FMA (`target_feature = "fma"` or arm64), `libm::fma`
  elsewhere. Call `fma(a, b, c)` exactly where the C calls `__builtin_fma`.
  Never fuse what the C keeps apart (Rust never contracts `a * b + c`, like the
  C built with `-ffp-contract=off`), and never split what it fuses.
  Keep fused operations centralized there.
- **Constants.** Rust has no hex-float literal: write `b(0x3ff0000000000000)`
  (`f64::from_bits`), with the C's literal in a comment where it helps.
- **Integers.** Use `u64`/`i64`/`u128` as the C does. Where the C relies on
  unsigned wraparound, write `wrapping_add`/`wrapping_sub` explicitly.
- **Float to int.** Rust's `as` saturates, which adds compares and conditional
  moves on the critical path. Plain `as` is fine off the hot path or where the
  C's own bounds make truncation and saturation agree. On a hot path use
  `nearest_i64(y)` (`lib.rs`), exact for |y| < 2^51 and equal to
  `(int64_t)roundeven(y)`, with a comment citing the C line and the range.
- **NaN.** Where the C returns `x + x` for a NaN argument (or for an
  infinity or a zero on the same path) return `quieted(x)`; where a function
  of two arguments returns a NaN from either (`x + y`, or `x + x` with `y`
  possibly a NaN too) return `quieted_of_two(x, y)`, its first argument
  first; where it returns
  `0./0.`, `x - x` or another invalid operation's NaN return `DEFAULT_NAN`
  (`src/nan.rs`, and "NaN results" above). Never `f64::NAN` or arithmetic on
  a NaN for a result: their bits are the target's. The oracle checks the bits.
- **Dropped.** `errno`, the raising of floating-point exception flags in the
  hardware (`NAME_status` returns IEEE 754's flags as a value instead; see
  Exception status), `volatile` overflow and
  underflow tricks (return the value directly), `__builtin_expect`, `cold` and
  `noinline` attributes, and SSE or inline-assembly branches (use the portable
  branch of the C). `roundeven_finite` is `f64::round_ties_even`.
- **Giving up.** Where the C prints a request to report an input and calls
  `exit(1)`, because it cannot establish the rounding, the port finishes the
  conversion it was making and returns that closest result as the error. The
  public forms are built on one `#[inline(always)]` core that returns
  `Result<f64, f64>`: `NAME` returns the closest result either way, and
  `NAME_status::<R>`, where the function has modes, returns
  `Result<(f64, Status), RoundingUnproven>`. `atan2` and `pow` also keep
  `try_NAME`, whose error is `RoundingUnproven`, from before the modes; later
  functions get no `try_` form. `atan2` can give up in `tint_tod` and `pow`
  after its last phase. Neither has a known input that does so.
  Until revision b438e5e4 `atan2`
  gave up on 25 input pairs of its own worst-case file (26 lines, one listed
  twice), which this port reported; the C now answers them, and the pairs with
  the same significands and both exponents shifted alike, with y/x (its
  `exceptions`, which the port follows), and a unit test holds that answer to
  MPFR's correctly rounded result on each pair, with `y` positive and negated
  (`atan2/known.rs`, ours, not a translation: the results in all four rounding
  modes, as MPFR computes them with `tests/mpfr/atan2.c`, built by `./test`
  with Nix's `mpfr` and `gmp`, and compared with the table bit for bit).
  Another holds the port to MPFR on upstream's families themselves: every
  entry of its table with the four sign combinations, scaled across the
  exponent range and until y is subnormal (87,572 inputs). The pin resolves
  the previously undecided subnormal pairs by normalizing both inputs.
  The oracle build renames
  `exit` so that the C returns to the harness, which then requires the port to
  return MPFR's result on each input the C gives up on (`aborts=N` and
  `mpfr_checked=N` in its report; the digest still takes those inputs as the
  C's give-up, so it stays comparable with earlier runs). For a
  function marked `continues` in `tests/oracle/functions.txt` (atan2), a
  second build lets `exit` return so that the C finishes its conversion; it
  must agree with the oracle everywhere else, and `continuing_differs=N` counts
  the give-up inputs where its approximation is not MPFR's result (none at the
  pin; 2, the inputs just below a midpoint, before b438e5e4). The give-up path
  itself is also held by unit tests that call it directly: atan2's on
  undecided values a tiny distance from a double or a midpoint, whose closest
  result must be their correct rounding (the inputs that reach it through the
  public function, the 32 with a subnormal y above, are in neither the
  worst-case file nor the random inputs), pow's on its own approximation (no
  known input reaches it; its C ends at its `exit`).
- **Partial writes.** Where the C writes only some fields of its destination
  (`add_dint_11` of `pow` sets `hi`, `ex` and `sgn` and leaves `lo` as it was),
  the port takes the destination's old value as an argument and keeps its `lo`.
- **Unreachable tables.** A table that the fast path always decides before the
  accurate path reads it (the `exceptions` of `cos` and of `tan`, which the
  public function never reaches for some of their arguments) has a unit test
  of the accurate path, `exceptions_are_rounded_correctly`, and a control in
  the function's `tests/core-math/functions/NAME.sh` (`unit_control`) that
  changes one entry and requires that test to fail.
- **Missing initializers.** Where the C declares `T[4][17][3]` and gives fewer
  entries (acosh's `LL`), the rest are zero: write the zeros.
- **Long tables.** A table that does not fit in 500 code lines is written in parts, one file each (`tables_c_1.rs`, ...), and joined at compile time by `crate::join` in a file of its own (`tables_c.rs`); a missing or extra row fails the build.
- **Bits on the critical path.** LLVM does integer operations on the bits of
  a double in a general register, moving the value out and back, about three
  cycles each way; GCC stays in the vector register (`vandpd`, `vpaddq`). On a
  critical path, write the operation in a form LLVM keeps in the vector
  register, with the same bits: `crate::neg_clear_fraction` masks `-x`, a
  value with no other use, to clear a fraction; a multiplication by 2^k adds
  to the exponent of a normal result (`scale` in exp). In the vector register
  too, LLVM may give a mask or a negation the integer domain (`vpand`,
  `vpxor`), a cycle more each way on Zen 2 than GCC's `vandpd`; it did for
  `|x|` when its bits also went to a general register for the comparisons,
  so cosh, sinh, tanh, atanh and tan compare it as a double ("Comparing as
  doubles" in `src/lib.rs`). Keep the integer operations of rare cases out of
  the hot function too:
  otherwise LLVM may merge every result in a general register (exp leaves them
  to its cold `cr_exp`). Each such change needs the oracle to agree.
- **Cold paths.** The C marks some accurate paths `cold`; where the Rust compiler inlines one into the fast path and the fast path then pays register saves on every call (`log10`), mark it `#[inline(never)]`. This changes no result.
- **Out-pointers** become returned tuples; `(ch, cl) = muldd(...)` reads the
  old `cl` first, as the C passes it by value.
- **Helpers.** Keep each function's own copy of `fasttwosum`, `muldd`, `polydd`
  and the rest, even when two files look alike, unless the C is textually
  identical. A later upstream diff then applies to one file cleanly.

## Adding a function

Every new function comes with its four rounding modes and its exception
status, so there is one process (the recipe, with the lessons of `exp`, `log`
and `sin`, is in `docs/plan_context/full-port.md`, "Adding a function's modes
and status").

1. **The port.** Under `src/NAME/` (`mod.rs`, `status.rs`, and the accurate
   path and tables in files of their own), exported from `src/lib.rs` as
   `NAME` (round-to-nearest, `NAME_with::<Nearest>`), `NAME_with::<R>` and
   `NAME_status::<R>`. Every table of the C comes from the generator (see
   Tables), never from a hand or throwaway conversion: add a manifest file
   (`tools/tables/manifest/NAME.lua` for the tables of the file, and
   `NAME_inline.lua` for the arrays written inside functions, whose markers
   you put in the source by hand) and run the generator, inside `nix develop`
   (without `rustfmt` it rewrites every table file unformatted).
2. **The oracle.** Add `NAME 1` (or `NAME 2` for two arguments) to
   `tests/oracle/functions.txt`, a `Case` to `tests/oracle/cases.rs` (the bits
   where the C changes branch, `thresholds`; the domain, `positive`,
   `exponents` and `interval`; and an `extra` generator, in
   `tests/oracle/extras.rs` or its modules, for the inputs the C is
   particular about: exact results, a table of exceptional cases) and
   `NAME_matches_core_math` to `oracle_tests!` in `tests/oracle/main.rs`. For
   a function of two arguments the inputs are pairs, the special inputs are
   the product of a thinned list of special values, and `extra` pushes pairs.
3. **The registry.** One line in `tests/support/functions.rs`:
   `NAME: One(NAME_with), One(NAME_status);` (`Two` for two arguments). From
   it follow the four tests of the modes, the four of the status, the C's
   flags against the table, the port's against the table, the lines the check
   requires, and the function's arity and modes in `./bm` and
   `examples/perf.rs`. Write the table of the flags IEEE 754 requires by hand,
   `tests/support/NAME_status.txt` (the header of `exp_status.txt` explains
   its directives).
4. **A C that can give up.** There is no new `try_` name (a downstream
   consumer refuses any beyond `try_atan2` and `try_pow`): the plain `NAME`
   and `NAME_with` return the approximation the accurate path reached, and
   `NAME_status::<R>` returns `Result<(f64, Status), RoundingUnproven>`
   (`TryOne` or `TryTwo` in the registry), as `pow`'s does. See Giving up.
5. **The controls**, in `tests/core-math/functions/NAME.sh` (one file per
   function, sourced by the check, with a `controls_NAME` function that uses
   `control` and `unit_control` from `tests/core-math/lib.sh`): a table
   constant wrong (by one ulp where one ulp changes some output; the Newton
   steps of `cbrt` correct a first approximation that is one ulp off, so its
   controls change the constants enough to matter), one fused multiply-add
   split into a multiplication and an addition (choose one whose split
   changes some output), each rounding decision made wrong in a directed
   mode, each flag decision made wrong, and one row of the table of flags
   made wrong, for the port and for the C. Each must fail with the harness's
   own message, or the check rejects it. Each control has its own copy of
   the crate; the check runs them eight at a time and reports them in the
   order they are declared, so a control's place in its file is free.
6. **Speed.** At most 10% slower than the C, throughput and latency, in every
   mode: `./bm --functions NAME --rounding nearest,upward,downward,towardzero`.
   Add the function's domain bits to `benchmarks/math/run.sh` (CORE-MATH's
   `src/generic/NAME/random_under_test.h`, one domain per argument).
7. **The documentation.** Regenerate the coverage table (`nix develop -c luajit
   tools/coverage/generate.lua --c CORE_MATH_CHECKOUT --write`), name the
   function in the text of "Rounding modes" and "Exception status", and add
   the notice of a new copyright holder to `NOTICE`
   (`tests/core-math/notices.sh --notice . > NOTICE`).

The oracle compares every line of `NAME.wc`, the special values, and 12 million
fixed-seed random inputs, bit for bit, with the FMA instruction and with
`libm::fma`, in each of the four modes (`NAME_with`, against the C run under
`fesetround`) and with the flags the C raises (`NAME_status`); the two runs
must have the same digest. Nothing else needs registering: the check names are
generic.

## Taking an upstream change

Track upstream by advancing the whole pin by default. Review a selective
backport only if a specific upstream change blocks the update.

1. Diff all formats between the pinned revision and the new one, including
   headers, worst cases and compiler flags.
2. Map each changed line through the source-map comments to our file and port
   it with the conventions above.
3. Change `rev` and `hash` of `coreMathSource` in `flake.nix`, then regenerate
   the tables (see Tables); the check fails until the committed tables are
   the new C's.
4. Run the check and the benchmark. The oracle confirms the bits; the
   benchmark confirms the speed.

## Running

- Check: `nix build .#checks.x86_64-linux.test -L` (what `./test` runs). It
  joins checks built on their own, so an edit reruns only those that read
  what it changed. `checks.oracle` runs clippy and rustfmt, builds the C
  oracle (`-O2 -ffp-contract=off -fno-fast-math -frounding-math -mfma`),
  compares every function with FMA on and off, and runs the controls; it
  reads the crate, its tests and the C, and no lemma or documentation.
  `checks.proofs` and `checks.anchors` are the lemmas (see Proofs), and
  `checks.targets`, `checks.tables` and `checks.coverage` the targets, the
  tables and the README's coverage table. Its
  output (the summary, the digests and every run's log) leaves out the
  temporary directory, durations and thread numbers, and sorts the lines of
  tests that run in parallel, so `nix build --rebuild` reproduces it exactly.
- Locally, with the toolchain and the vendored `libm` available:
  `tests/core-math/check.sh CRATE_DIR CORE_MATH_SOURCE OUT_DIR`.
- Exhaustive comparison of the binary32 functions with the C (not part of `./test`):
  `tools/exhaustive32/run.sh [--functions "expf logf sinf"] [--threads N] OUT_DIR`
  (`docs/plan_context/binary32.md`). The binary32 benchmark is `./bm32` (the options of `./bm`).
- Run `tools/binary16/check.sh . oracle16` for the exhaustive binary16
  checks with the `f16` feature. Use `./bm16` to benchmark those functions.
- Benchmark: `./bm [--json FILE] [--functions a,b] [--samples N]
  [--count N] [--repeat M] [--jobs 12] [--cpu x86-64-v3]
  [--rounding nearest,upward,downward,towardzero] [--status]`. It follows CORE-MATH's `perf.sh`:
  fixed-seed inputs of each function's usual domain, throughput and latency,
  C against Rust at opt-level 3 and at opt-level s, on one
  core and on 12, with identical result digests required. Both programs use
  thread CPU nanoseconds per call on Linux x86-64. Only the benchmark example
  needs a Rust FFI call for this clock. Each worker must return one complete
  set of samples. The target is Rust at most 10% slower than C at opt-level 3
  on a quiet machine. Directed results still need qualification
  (`docs/plan_context/qualification.md`). A ratio above 1.00 outside
  the spread is still worth its cause found in the assembly (bounds checks,
  saturating casts, missed inlining, a double moved to a general register and
  back, an integer-domain mask) before anything else. It runs on this host, not in the Nix sandbox, so rerun single
  functions with a higher `--repeat`, interleaving C and Rust, when the machine
  is busy.
  With `--rounding` (with `--functions` naming only functions of the registry
  `tests/support/functions.rs`, the ones that take a mode, which `./bm` and
  `examples/perf.rs` both read)
  each listed mode is timed as well: the C runs under `fesetround` of the mode
  (checked with `fegetround`), built with `-frounding-math` as the oracle
  builds it, against `NAME_with::<mode>` of the crate, with the digests of both
  compared per mode. The C is also timed at round-to-nearest with and without
  `-frounding-math` (columns `C_ns` and `C_rm_ns`), and `--status` adds the
  cost of `NAME_status::<mode>` against `NAME_with::<mode>`.

## Tables

Every table of the port that comes from an array of the C is written by
`tools/tables/generate.lua` (LuaJIT) from the pinned CORE-MATH source: hex
floats become `b(0x...)` bits by integer arithmetic, integers, `U128(low,
high)`, and the `dint64_t`, `qint64_t` and `tint_t` structs keep their fields,
and the comments between the C's rows come along. A table is described once,
in `tools/tables/manifest/` (one file per function): its Rust file and
constant, its C file and array (`nth` picks the n-th array of that name), the
`kind` of its elements and, for a table too long for one file, `split` (rows
per part; the parts are files of their own joined by `crate::join`). The
generator owns only the lines between `// BEGIN GENERATED NAME ...` and
`// END GENERATED NAME`; the license header, the provenance line, the
documentation and the `use` lines stay as written. rustfmt formats the result.

Regenerate every table in place, with CORE_MATH_SRC a checkout of CORE-MATH at
the revision pinned in `flake.nix` (the directory that holds `src/binary64`):

    nix develop -c luajit tools/tables/generate.lua --c "$CORE_MATH_SRC" --write

`./test` runs the same generator into a temporary directory and requires every
committed table file to be byte for byte the regenerated one (`checks.tables`,
`tests/core-math/tables.sh`). It also compares the bits the generator gives
every floating literal with the C compiler's own conversion, and has controls:
a committed table changed by one ulp, a digit changed in a copy of the C, a
table constant missing from the manifest, and a table too long for its file
each fail with the check's message. A table constant in `src` (any `const` or
`static` array, even one inside a function) that the manifest neither
generates nor lists as exempt, with its reason, in
`tools/tables/manifest/exempt.lua` fails the generator.

To add the tables of a new function, add its manifest file and run the
generator with `--new` (a file that does not exist yet is created from a
template: the C file's license header, a provenance line, the imports of the
element kind), or write the file with markers around each table constant and
run with `--adopt` for a table already typed. `tools/tables/values.lua OLD NEW`
compares the generated constants of a regenerated file with the old file by
value, ignoring comments and the spelling of literals.

The initial Nix package targets x86-64-v3 on Linux. As source, the library also
builds for every target ExNative compiles for, at each target's baseline CPU
(`checks.targets`: Linux, macOS, Windows and WASI). Run `nix build` for the
library and `./test` for the complete qualification check. See [INTENT.md](INTENT.md)
and [PLAN.md](PLAN.md) for the scope and current work. The public API is under
development with ExNative, its first downstream user.
