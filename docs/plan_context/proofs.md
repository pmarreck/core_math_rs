# Machine-checked proofs of the port's own rounding reasoning

## Why (owner, 2026-12-09)

"We need to be as strict as we are capable of being here: this kind of
library will underlie many other important things." CORE-MATH proves its own
algorithms; the port adds reasoning of its own wherever it replaces the C's
hardware rounding in a directed mode with something cheaper than exact
emulation (round_pair, round_pair_scaled, round_tail, the biased sum of cbrt
and rsqrt). Tests against the C cover millions of inputs, but the inputs where
such reasoning can fail are rare by construction (sums within a tiny distance
of a double), so random testing almost never reaches them. Those statements
are to be proven for every input they cover.

## Tool (owner decision, 2026-12-09)

SMT with the IEEE 754 floating-point theory of SMT-LIB (`QF_BVFP`): it models
binary64 bit for bit, the four rounding modes, fused multiply-add, and the
reinterpretation of a double's bits as an integer, so a statement about every
pair of doubles is a decision problem. Each lemma is checked by two
independent solvers, Bitwuzla and cvc5 (both in the project's nixpkgs pin:
Bitwuzla 0.9.1, cvc5 1.4.2), as part of ./test.

Considered and not used for this: Google's anneal (a Lean-based verifier for
Rust; its alpha refuses floating point, so it could only cover integer-only
code such as rsqrt's refinement).

## Design

- A lemma is an SMT-LIB file under `tests/proofs/`: the negation of the
  statement, which must come back `unsat` from both solvers.
- Each lemma has a control: a variant with one precondition dropped or one
  constant changed, which must come back `sat` (the lemma is not vacuous, and
  the check can fail).
- Each lemma names the exact Rust source lines it models; the check fails when
  one of them is no longer in the source, until the lemma is reviewed.
- The transcription from Rust to SMT-LIB is itself checked: the lemma's
  expressions are evaluated by the solver on concrete inputs and compared with
  the Rust functions' results.
- A shortcut whose preconditions are not themselves proven checks them at run
  time and falls back to exact emulation when they fail, so the lemma is the
  whole argument.

## Findings so far

- 2026-12-09, rsqrt's biased sum: the hand argument (docs/plan_context/
  directed-speed.md) claimed the C's test `d <= 23 || de > 100` catches every
  argument the biased sum can get wrong. Bitwuzla found a counterexample in
  1 to 5 s: r near 2^-955 with a subnormal dr, where `de` compares exponent
  fields and a subnormal's field is 0. rsqrt's r never lies there (its results
  are in about [2^-512, 2^537]), but the argument had not said so. With r
  restricted to [2^-513, 2^538), the binade margin and |dr| <= 3.5 units of
  r's last place, both solvers prove the statement for upward and downward
  (Bitwuzla 3 to 4 s, cvc5 10 to 15 s per mode).
- 2026-12-09, the guarded design of cbrt and rsqrt (directed-speed.md): six
  lemmas, one per function and directed mode, each proven by both solvers
  (rsqrt 1.4 to 4.4 s, cbrt 23 to 185 s per lemma and solver; the whole check
  about 3 minutes on 24 cores). Every condition the code checks is needed: a
  control drops each one and both solvers find a counterexample.
- A control can be vacuous too: the first cbrt control set the bias to the
  full half gap, expecting a counterexample at sums on the grid, but
  Bitwuzla proved the lemma anyway (a sum on the grid has residual 0, which the
  C's test catches). Every control is therefore run, never assumed: the check
  fails on a control that comes back unsat.
- 2026-12-09, round_sum: the first lemma for every pair of doubles came back
  sat in all three directed modes within a minute (Bitwuzla). The
  counterexamples pair an operand near the largest double with a large one of
  the other sign: TwoSum's `s - a` overflows to infinity, its error is NaN,
  every step test on it is false, and the result is the round-to-nearest sum,
  one place off. A C program under `fesetround` gives the solver's value for
  each of the three. A fallback design (TwoSum, then the ordered sum where
  the error is not finite) was proven too, in two lemmas, but one of them took
  65 to 71 minutes per mode in Bitwuzla alone. Fast2Sum on the operands
  ordered by magnitude needs one lemma per mode, proven for every pair of
  doubles by Bitwuzla (6 to 9 minutes) and cvc5 (25 to 36 minutes), and the
  control without the ordering is sat: it replaced TwoSum. The regression test
  checks the three counterexamples and 200,000 pairs near the largest double
  against the exact sum as integers; no comparison of a ported function with
  the C had met such operands.
- round_product, under its contract (a product zero only for a zero operand,
  and otherwise at least 2^-969 in magnitude), is proven by Bitwuzla in under
  2 s per mode, and the control without the bound is sat (scratch, not yet in
  tests/proofs).
- The two solvers share a component: in the packages the proof check builds,
  cvc5 1.4.2 and Bitwuzla 0.9.1 both take the same SymFPU derivation as a
  build input (checked with nix-store --references). Two solvers therefore
  guard against a fault in either's search, not in the floating-point
  encoding they share; a Z3 pass and exhaustive checks on a tiny format would
  (rust-fp-verification.md).
- 2026-12-09, round_product made total. Its contract (product zero only for
  a zero operand, otherwise at least 2^-969) was checked by debug assertions
  only, which the release builds of the tests leave out, so no caller was held
  to it. A first total design scaled small products (fma(a 2^550, b 2^550,
  -s 2^1100)); the lemma for products of at least 2^-969 took 1 to 4 s in
  both solvers, but the one for smaller products timed out at 90 minutes in
  both, likely because the scaled fma and the claim's product multiply
  different operands, so the solver cannot share their multipliers. The
  design kept reads the error's sign from the sign bit of fma(-a, b, s) and
  fma(a, b, -s), which IEEE 754 keeps when a nonzero value rounds to zero: the
  same operands as the claim, one fma per call, and a lemma for every pair of
  doubles proven in 3 to 9 s per mode in both solvers. The control that reads
  the sign by comparison with zero is sat in both. The same tests pass with
  the hardware fma and with libm::fma.
