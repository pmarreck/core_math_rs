# Machine-checked proofs of the port's own rounding reasoning

## Why (owner, 2026-12-09)

"We need to be as strict as we are capable of being here: this kind of
library will underlie many other important things." CORE-MATH proves its own
algorithms; the port adds reasoning of its own wherever it replaces the C's
hardware rounding in a directed mode with something cheaper than exact
emulation (round_pair, round_pair_scaled and the biased sums of cbrt and
rsqrt). The exponential family no longer uses round_tail because its error
bound was unproved. Tests against the C cover millions of inputs, but the inputs where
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
- 2026-12-10, a hole in the checks, found by a side review: an unsat covers
  only the inputs the definitions allow, and nothing checked that the
  definitions allow every input. The first exact_fma model fixed four helper
  constants by properties (a shift "that puts the top bit at 125 with no bit
  lost", a length "with 2^(l-1) <= x < 2^l"); a property no value meets for
  some x drops that x from the query without a word, and the vectors check
  (definitions, arguments fixed, values negated: unsat) passes such a line
  too. Shown by hand: round_sum_upward with an assertion that excludes 407 of
  its 420 upward vector lines passed that check on every line
  (.evidence/proof-form/witness-demo.txt). Three checks now close it.
  form.lua admits before the claim only declarations, definitions and
  bindings of a helper to the bits of a double, which always have a value
  (every value of the binary64 sort decodes some 64-bit vector), with no
  cycle among them; the arguments come first. lemma.sh requires the
  hypotheses (the claim's assertions before its last) to be sat with the
  definitions. vectors.sh requires the definitions to give the code's values
  at each line (sat) as well as nothing else (unsat). Every lemma must have a
  control the solvers refute (round_product toward zero had none), and five
  controls alter lemmas so that the new checks must reject them. The
  committed lemmas all passed the form check unchanged; exact_fma was
  rewritten with leading_zeros computed by halving, i32 as 32 bits, and a
  claim that no operation overflows.

## For the write-up to CORE-MATH (owner, 2026-12-10)

The lemmas prove the port's own additions (software rounding in place
of the C's fesetround), not the C. Where the method could reach the C:
the pinned source (2a0cf1c8) defines its error-free transforms in each
function's file, and in src/binary64 there are 27 definitions of fasttwosum,
3 of fast_two_sum, 3 of two_sum, 4 of fast_sum, 11 of a_mul, 10 of d_mul
and 8 of s_mul. Each is small enough for a lemma like round_sum's, for
every pair of doubles and in every mode the C runs it under (it computes
under the caller's fesetround). What such a lemma would show depends on
the precondition each call site needs (the classic result makes Fast2Sum
error-free in round-to-nearest when its first operand is the larger and
nothing overflows; under a directed mode a lemma would settle what holds),
and the call sites are beyond a lemma of the helper alone; the LLVM-IR
translator item would let lemmas be generated from compiled code, C or Rust.

### Directed modes: the match rests on CORE-MATH's error bounds (owner, 2026-12-12)

In the three directed modes the C computes its fast path's fh, fl and eps
under fesetround, in the mode; the port computes them to nearest and uses the
mode only in its rounding test (round_pair, round_pair_scaled, scaled_test,
decide_exact). The two programs reach that test with slightly different
values. The lemmas show that wherever the port's test answers, the C's test
on the same values gives the same answer. They do not show that the C
computes those values. That both answers are the correctly rounded result
rests on CORE-MATH's published error bounds (its analysis, not ours) holding
for the to-nearest evaluation as well, and on its accurate path rounding
correctly where the tests decline. The oracle's comparison with the C finds
no difference in any mode, on millions of inputs.

The write-up says the match "rests on CORE-MATH's error bounds"; it does not
say the port is "proven identical" to the C. The README says the same when
round_pair and round_pair_scaled move to "Proven so far": what the lemma
proves is the test on given values, and the rest is CORE-MATH's bound.

## exact_fma: the multiplier is the obstacle (2026-12-10)

The model of exact_fma against `(fp.fma RM a b c)` timed out after 6 hours in
both solvers in all three modes (.evidence/smt/exact2/, not tracked). Split by
alignment, Bitwuzla proved three pieces in under a minute and timed out on five
after an hour each. With b a power of two (a trivial product), the hardest of
those took 6 seconds; with operands restricted to normals, or the product written
as a 106-bit multiply, it still timed out. The solvers are asked to show that the
code's integer multiplier and the one inside fp.fma agree: two differently built
multipliers, which bit-blasting cannot relate.

The way around it splits the claim so no query holds two multipliers:

- decoding: the code's sign, m and q of each operand give its value exactly,
  x = (-1)^neg m 2^q, in binary128. unsat in Bitwuzla (1 s) and cvc5 with
  --fp-exp (5 s); a control with a flipped sign is sat in both.
- core: the code's result is the exact value of its own product pm 2^qsum plus c
  (pm converted exactly to binary128), rounded in the mode to binary128 and then
  to binary64. Its spec gives the expected values on the four regression cases.
  Upward: unsat in Bitwuzla in 3099 s, and each of the five hard pieces in 32 to
  1268 s. The other modes, and cvc5, are running.
- argued, not machine-checked: m_a 2^q_a m_b 2^q_b = (m_a m_b) 2^(q_a + q_b);
  and in a directed mode, rounding to binary128 and then to binary64 equals
  rounding once to binary64 (the second rounding sees a value that the first
  moved only toward the same side, and binary64's breakpoints are binary128
  values). The README would state both, and that binary128 is experimental in
  cvc5 (--fp-exp) and standard in Bitwuzla.

## round_fma's main path over the exact product (2026-12-11)

cvc5 left 24 of round_fma's main-path pieces open after 3 to 4.7 hours each
(Bitwuzla proved them all). Each holds three multipliers of the same a and b:
uh = a b, ul = fma(a, b, -uh), and the spec fma(a, b, c). The same split as for
exact_fma removes them (.evidence/smt/fma/abstract/, not tracked):

- product (unsat in Bitwuzla, 2 s, and cvc5 --fp-exp, 15 s): for finite nonzero
  a and b, the binary128 product of the widened operands is exact, normal, its
  significand N has at most 106 bits, and N <= (2^53 - 1)^2 or N is even. A
  control with the bound lowered by 2 is sat in both (the bound is reached).
- abstract: for every binary128 P with those properties and every double c, the
  main path with uh = RN64(P) and ul = RN64(P - uh) gives RM64(RM128(P + c)), and
  P - uh is exact in binary128. No multiplier. The first version allowed any
  106-bit N; Bitwuzla found P = (2^106 - 2^41 + 1) 2^-1075, which no product is,
  where uh rounds up to 2^-969 and ul is inexact. 90 vectors (P exact from
  __float128, C's fma under fesetround) give C's result for both the spec and
  the code; with the final rounding changed to nearest, 13 of 30 miss.
- argued: SMT-LIB defines fp.mul and fp.fma as the rounding of the exact real
  product, so with P = a b they are RN64(P), RN64(P - uh) and RM64(P + c); and in
  a directed mode RM64(RM128(x)) = RM64(x).

## Round-2 merge: log2p1 and log10p1's tiny range (2026-12-11)

The ports (branch port-log2p1-log10p1) shorten the C's cr_FUNC_accurate_tiny
in the directed modes: for a normal argument, s_mul in round-to-nearest and one
round_sum in the mode; below CLOSED_BELOW, the exact rounding of x (H + L) in
integers. Lemmas that the port equals the C bit for bit, in every directed mode
(.evidence/smt/round2/log2p1/, not tracked; their definitions agree with the
real C on 237 vectors, and a control misses 24 of 44), timed out after 30
minutes in both solvers for the normal branch. They are expected to: port and
C round two approximations of x (H + L) that differ by about 2^-106 relatively,
so they agree everywhere only if no argument comes that close to a breakpoint,
a worst-case search over 2^52 significands that CORE-MATH settled by its own
analysis and that SAT has to redo blindly. Under the proof policy the shortcut
gives way to exact emulation: the port runs the C's sequence with each
mode-dependent operation through a proven helper (round_product, round_fma,
round_sum), bit for bit the C's by construction; the range (|x| < 2^-105 or
2^-900) is too rare for the cost to matter. To do after the branch is rebased
onto yolo.

## The links: no step argued on paper (2026-12-11)

The owner asked that every step be checked by at least one solver, ideally
both. Bitwuzla can relate a binary64 multiplier to the binary128 one of the
widened operands (.evidence/smt/links/, not tracked), so each argued step is now
a lemma:

- mul-wide: fp.mul RNE a b = RN64(P) for finite nonzero a and b. Bitwuzla 21 s;
  cvc5 (three modes, --fp-exp) timed out at 20 minutes.
- fma-nearest: fp.fma RNE a b (-uh) = RN64(P - uh), uh = fp.mul RNE a b finite.
  Bitwuzla 88 s.
- fma-upward, fma-downward, fma-towardzero: fp.fma RM a b c = RM64(RM128(P + c))
  for finite nonzero a, b and c, the double rounding and the definition of
  fp.fma at once. Bitwuzla 1408, 703 and 222 s.
- exact-product: P = (-1)^negp pm 2^qsum, exact_fma's own unpacking and integer
  product, in four pieces by which operands are subnormal. Running.

cvc5 has 3 hours on each link.

Results at 03:45 (2026-12-11), all under load (about 60 solver processes and
the full suite at once):

- round_fma abstract, upward: all 16 pieces unsat in Bitwuzla (38 s to 9857 s);
  in cvc5 --fp-exp, 6 of 16 within 3 hours (big-opposite-far, big-same-far,
  big-same-n1, opposite-far, same-far, same-n1), the other 10 not. Downward and
  toward zero: whole lemmas not solved in 3 hours by either; their 32 pieces are
  running in Bitwuzla.
- exact_fma core: unsat in Bitwuzla in all three modes (upward 3099 s, toward
  zero 974 s, downward 5798 s); cvc5 running.
- exact_fma decoding: unsat in both solvers in all three modes (0 to 8 s).
- exact-product link: not solved in an hour by Bitwuzla in any piece. The model
  unpacks each operand from its bits by its own ite, fp.mul through the
  conversion to binary128: equal values from circuits that share nothing, the
  same obstacle as before. It needs another formulation; 3 hours each in both
  solvers are running meanwhile.
- log2p1 and log10p1's tiny range against the C: none of the 18 lemmas solved
  in 30 minutes (normal branch) or 2 hours (the integer branch), as expected
  (above); the ports take the emulation instead.
- 04:23: round_fma abstract, downward and toward zero: all 32 pieces unsat in
  Bitwuzla (43 s to 3606 s). With upward, every piece of the main-path lemma in
  every mode is proven in Bitwuzla (48); their coverage of the main path is
  checked when the lemmas join tests/proofs (lemma.sh).

## exact_fma's link to fp.mul: what works and what does not (05:00, 2026-12-11)

The exact-product link (P = the code's (-1)^negp pm 2^qsum) does not solve whole
or by normal/subnormal pieces (an hour each). Split instead:

- congruence: for every binary function M on binary128 (fp.mul RNE among
  them), M(wide a, wide b) = M(decoded a, decoded b), with decoded the code's
  (-1)^neg m 2^q (congruence-uf.smt2, QF_UFBVFP). Unsat in Bitwuzla (1 s) and
  cvc5 (4 s): the decoding equalities and congruence closure, no multiplier.
  Its control (the decoded operands swapped) is sat in both.
- int-product: for integers x and y below 2^53 with bit 52 set, the binary128
  product of their conversions is the conversion of the u128 product x y.
  Bitwuzla 5 s; cvc5 not in 15 minutes. It solves because the normalization of
  each conversion is then a constant, so rewriting brings both sides to the same
  word-level bvmul x y; with the top bit fixed by an assertion instead of by
  construction (x40) it does not solve in 15 minutes, so the pieces for smaller
  significands must build x as 2^k plus a k-bit integer.
- scaling and signs (gen-scaled.lua): with free exponents qx and qy, the
  decoded values' range checks put ite terms in front of each multiplier input,
  and the pieces (52, 52) and (40, 52) did not solve in 15 minutes; (0, 17)
  (x = 1) solves at once. Next: a form of the scaling in which the exponent
  does not reach the significand path (for instance, the decoded value built
  from its fields with a constant prefix, in pieces of the exponent range).

## The night's results, and the exp family's rounding test (07:20, 2026-12-11)

- exact_fma core: unsat in Bitwuzla in all three modes, whole (upward 3099 s,
  toward zero 974 s, downward 5798 s) and in the five hard pieces of upward
  (32 to 1268 s). cvc5 --fp-exp ran 7 hours on each whole lemma and each
  piece and finished none: the core is Bitwuzla's alone, and its lemma will
  carry the solvers line that says so. Decoding: unsat in both (0 to 8 s).
- round_fma abstract in cvc5: upward 6 of 16 pieces (3 hours each); downward
  and toward zero, the far and n1 pieces and two n3 pieces of toward zero
  (14 of 32 at 07:10, the rest running to 2.5 hours). Bitwuzla has all 48.
- round_pair with its contract checked at run time (eps >= 2^-62 and
  |fl| + 2 eps < 2.441e-4, the double 0x3F2FFEA308AE246B): unsat in Bitwuzla
  in all three modes (528 to 617 s). cvc5 did not finish in 2 hours in any.
  The lemmas are now tests/proofs/round_pair_upward.smt2 and its siblings
  (the claim: where round_pair gives Some(r), the C's test in the mode gives
  r too), to be solved through lemma.sh tonight.
- Found while writing them: the C's rounding test, `fh + (fl + eps)` and
  `fh + (fl - eps)`, rounds both additions in the mode (exp.c line 417, run
  under fesetround). exp, exp2, exp10 and expm1 rounded `fl + eps` and
  `fl - eps` to nearest, and so did the reference the helpers' tests compared
  round_pair with. At a tie of `fl + eps` the two tests differ: with fh = 1,
  eps = 2^-62 and fl = 2^-52 - 2^-62 + 2^-105, the C upward gets ub = 1 + 2^-51
  and lb = 1 + 2^-52 and fails, while the nearest version passes with
  1 + 2^-52 (checked in C, .evidence/c-test-tie). Its result is then right only
  if CORE-MATH's eps has room for the narrower interval, which is not shown.
  log, log1p and pow already rounded the inner sums in the mode. Now
  `c_test` (src/rounding/biased.rs) is the C's test, used by all four and by
  the tests; the regression test fails on the old test and passes on it. The
  lemma for round_pair compares it with the C's test as the C computes it.

## round_pair_scaled: its conditions checked (08:00, 2026-12-11)

The lemma in the form of round_pair's (where round_pair_scaled gives Some(r),
the C's test in the mode gives r) is sat within a second in every mode when
nothing restricts the inputs: a subnormal fh (upward), a negative eps
(downward), an eps far below the gap at fh (toward zero). Its documented
contract was not checked anywhere, and log, log1p, sin, sinpi, cospi and
expm1 call it. The code now checks two conditions and answers None outside
them, which sends the caller to the C's test:

- fh's exponent field is at least 54, so the half gap 2^(k-53) is normal;
- eps is at least 12 units in the last place of s = |fl| + the half gap, the
  unit read from s's exponent field and multiplied by 12 2^-52 (exact down to
  the subnormals). The inner sums of the port and of the C then round by at
  most 3 such units together, a quarter of eps, so the port's interval,
  widened by eps/4, covers the C's. A bound on |fl| itself rather than its
  unit loses up to a factor of two: 2^-48 (|fl| + the half gap) settled 43%
  of the settle test's inputs in one mode, against 95% required (log's fl reaches 2^-19 with eps = 0x1.b6p-69, 13.6 units). With 6
  units Bitwuzla finds a counterexample in 37 s (toward zero); with 12, none
  in 3 minutes per mode. The first try computed the unit by subtracting 52
  from the exponent field, which wraps for a small s: SMT found that too.

The lemmas are in .evidence/smt/helpers/scaled with their vectors, confirmed
in both solvers (936 lines; the constant moved one ulp fails 22 of them).
Bitwuzla and cvc5 get 6 hours each tonight; the lemmas join tests/proofs if
they are proven, so that no unproven lemma can stall the suite.

## Chains: the split proofs joined by a solver, not by eye (09:00, 2026-12-11)

A side agent noted, and the owner agreed, that the lemmas exact_fma's and
round_fma's proofs were split into were each checked alone while nothing
checked that they join: a value one lemma concludes about, defined otherwise
in the lemma that uses it, would leave every piece proven and the whole
unproven. Already the copies disagreed in text: product.smt2 and the fma links
define nonzero differently, and core's 2^qsum is an fp literal where decode's
is to_fp of a concatenation.

tests/proofs now has chain lemmas (lemma.sh, chain.lua). A lemma with lines

    ; by NAME ((ARGUMENT TERM) ...)
    ; opaque FUNCTION...

is proven by a glue query: its definitions, then each lemma it names with that
lemma's names renamed apart (NAME.K.X), its arguments defined as the terms
given and its claim asserted as a fact (hypotheses imply claim; its helpers
declared with their bindings, which hold for some value at every input by the
form check), then its own claim negated. Both solvers must answer unsat,
Bitwuzla first so a broken chain fails at once. The opaque functions are
declared without their definitions (sound for unsat: a model with the
definition is a model without it), which keeps multipliers out of the glue;
every lemma that defines one must define it with the same text, or chain.lua
refuses the chain. anchors.sh checks that every "; by" names a lemma, that no
lemma follows from itself, and that a lemma without anchors (one that states
only IEEE 754 facts) is used by some chain.

What it catches, on exact_fma's chain (upward) with the hard operations
named (.evidence/smt/chain-dev): the whole chain unsat in both solvers in
under a second; without the link not yet proven (product_exact: the code's
integer product is the binary128 product of the decoded operands) sat; a link
whose sum function rounds otherwise refused; core with c negated sat; the fma
link instantiated with a and b swapped sat (the uninterpreted fma is not known
to commute).

First chain in tests/proofs: exact_fma_value.smt2 (the code's value(x) gives
x exactly, for every finite x: unsat in both solvers in 2 s) and
exact_fma_decoded_product.smt2 (the binary128 product of the decoded operands
is that of a and b), which follows from it at a and at b with mul128
uninterpreted; solved whole it has the two-multiplier obstacle. Controls: the
bias one off and a wrong operand (sat in both), an opaque function defined
otherwise and a fact missing (lemma.sh refuses each), and a circle of two
lemmas (anchors.sh refuses it). Next: exact_fma's chain (once product_exact is
proven) and round_fma's (complete in Bitwuzla), their lemmas rewritten with
the operations named.

## round_fma's main path as a chain (11:30, 2026-12-11)

round_fma's main-path lemmas rewritten in the form, with every operation that
holds a multiplier named (.evidence/smt/chain-dev/fma, gen.lua writes them):
mul64, mul128, fma_nearest, fma_MODE, and near64, low64 and spec_MODE for the
binary128 roundings and sums; the main path after uh and ul is three functions
of uh, ul and c (path_tl, path_su, path_MODE), the same text in the abstract
lemma and the goal. The goal round_fma_main_MODE (the code: uh = mul64(a, b),
ul = fma_nearest(a, b, -uh), the path) follows from:

- mul_nonzero: a finite nonzero product means finite nonzero factors (unsat in
  both solvers at once; needed because the main test bounds the uninterpreted
  uh, not a and b).
- mul_wide, fma_nearest_wide, fma_MODE_wide: the links of 03:45 (Bitwuzla 4 s
  and 22 s for the first two).
- fma_product: the product's properties, without its exactness conjunct, which
  the chain does not need (unsat in both at once).
- round_fma_abstract_MODE: the abstract lemma, without the conjunct that P - uh
  is exact (not needed either), sub (the bits of su) an argument that a
  hypothesis ties to su, so that the goal can pass its own. Its 48 pieces run
  tonight in Bitwuzla, after the suite.

The glue is unsat in both solvers in all three modes in under a second. With
any one of the six facts left out it is sat in both, and so it is with the
abstract lemma's c bound to a, or with a and b swapped in the fma link. With
the path interpreted (two copies of its adders, the goal's and the abstract's),
Bitwuzla does not finish in 100 s, so the path is uninterpreted too.

chain.lua wrote `(and true)` for a lemma with no hypotheses, which Bitwuzla
rejects (an and of one term); fixed in the working tree (a fact is now its
claim, or hypothesis => claim, or (and ...) => claim). The existing chain is
unchanged in meaning and still unsat in both. mul_nonzero is the first used
lemma without hypotheses, so the round_fma chain will be its regression test.

Still joined by eye: the path models sum_to_odd by its specification and
round_sum by the IEEE sum, each proven against the code in its own lemma, and
the edge path (not main) and the integer path are outside this goal. Next: a
lemma tying the code's path to path_MODE through sum_to_odd and round_sum, and
a top lemma for every input from main, edge and exact_fma. Both need a used
lemma's helper (such as sum_to_odd's bits of s) to meet the goal's; either the
helper becomes an argument with its binding as a hypothesis (as sub here), or
chain.lua takes a term for a helper and makes its binding a hypothesis of that
use (sound: the lemma holds for every value of the helper that meets the
binding).

## round_fma for every input but the integer path, as a chain (11:45, 2026-12-11)

gen3.lua (.evidence/smt/chain-dev/fma) writes the whole chain, with chain.lua
(scratch copy in .evidence/smt/chain-dev/tools) taking a term for a used
lemma's helper. The top lemma round_fma_MODE is the code of round_fma (main
test, main path, fma_edge; the integer path's result left open, as before)
and follows from:

- round_fma_main_MODE (the chain above), with its helper sub the top's own;
- sum_to_odd, its code a function sum_to_odd(a, b, sb) and its specification
  odd_spec(a, b, sub), at the top's tl and ul (their bits helpers);
- round_sum_MODE twice (round_sum::<R>(th, v) and, on the edge,
  round_sum::<R>(a * b, c)) and round_product_MODE, each with its code a
  function of a, b and sb, made from the tests/proofs lemma by turning its
  definitions into nested lets (the result definition stays, for the vectors);
- fma_not_finite_MODE, fma_zero_factor_MODE and fma_zero_addend_MODE: the
  IEEE 754 facts behind fma_edge's three cases (unsat in both solvers at once).

The path is add_MODE(add_nearest(c, uh), odd_spec(path_tl(uh, c), ul, sub)),
composed of uninterpreted functions, so that the code's round_sum and
sum_to_odd meet the abstract lemma's operations by congruence. The glue of the
top lemma and of the main lemma are unsat in both solvers in all three modes
in under half a second. On the top lemma (upward): with any one of its eight
facts left out the glue is sat in both; so it is with sum_to_odd's sub given
tl's bits, its sb given round_sum's, round_sum's sb given the other use's,
the main lemma's sub given ul's bits, or sum_to_odd's operands swapped.

chain.lua now also requires that an opaque function's definition name only
its parameters, SMT-LIB's symbols and other opaque functions (in tests/proofs,
with the control chain-opaque-reference; the four chain steps and anchors
build in Nix). Without it, low64 named wide, and two lemmas defining wide
differently would have given one function two meanings in the glue.

Solved so far in their chain form: mul_nonzero, fma_product, the edge facts
and round_product (both solvers, seconds); mul_wide and fma_nearest_wide
(Bitwuzla 3 and 23 s); sum_to_odd's four far pieces (both, 2 to 16 s; cvc5
had timed out after 6 hours on big-same-far before). Tonight, after the suite:
the abstract lemma's 48 pieces and the fma links (Bitwuzla), round_sum and
sum_to_odd's near pieces (both; the originals took 6 to 32 minutes in
Bitwuzla and up to 2 hours in cvc5), and the original round_sum in Bitwuzla
to compare times. Still open: the integer path (exact_fma's chain, blocked on
product_exact), and moving all of it into tests/proofs, with the helper-term
change of chain.lua and its controls, after tonight's commit.

## exact_fma's product: built from fields, with value() normalizing (12:05, 2026-12-11)

Experiments (.evidence/smt/links/exp, Bitwuzla unless named):

- int-product, x's leading bit at k and y's at j, both by construction: about
  1 s when k >= j, not in 60 s when k < j (40/52, 20/52, 30/40, 45/50); with
  the binary128 multiplication's operands swapped (Y X), the k < j cases take
  about 1 s too. fp.mul commutes at once in both solvers (binary64 and
  binary128): word-level normalization. Still 53 x 53 pieces.
- The binary128 product of two values built from their fields (sign,
  exponent, 52 fraction bits; the significands' bit 52 set by construction)
  is the value built from the fields of the integer product: instant with the
  exponents fixed, not in 100 s with even one exponent free. The unpacking puts
  an ite (subnormal or not) on the significand, driven by the exponent field.
- With each exponent field a constant 4-bit prefix and 11 free bits, it takes
  3 to 5 s, signs free (cvc5 not in 110 s). The decoded operands' biased
  exponents, 15309 to 17406, are the prefixes 0111 and 1000: four pieces.
- Scaling the product at exponents 0 by qa + qb (both multipliers on the same
  fraction bits) does not solve in 110 s: the unpacking ite again.

So the product needs both significands normalized (bit 52 set). value() gives
a subnormal's fraction as is, with its leading bit anywhere from 0 to 51, and
relating the code's m_a m_b to the product of normalized significands is an
integer multiplier identity under variable shifts. Proposed code change, on the
cold integer path only, results unchanged: value() shifts a subnormal's
fraction by its leading zeros less 75 (bit 52 set) and lowers q by as much.
Its lemma (wide(x) = the binary128 built from (negative, q + 16435, m's low 52
bits), m's bit 52 set, q in [-1126, 971]) is unsat in both solvers at once;
with the shift one place short, or q one off, sat in both. exact_fma's core
lemma with that value() and the product as product_value (the binary128 built
from the fields of pm, whose top bit is then 104 or 105) holds on 12 concrete
inputs in all three modes, with subnormal operands among them (a broken
exponent fails); the whole lemma runs tonight in Bitwuzla.

The chain this gives (to build after the code change): value() and the
integer product as shared functions (value_m, value_q, imul); the core lemma,
the code equal to spec_MODE(product_value(imul(m_a, m_b), q_a + q_b, sign), c);
the value lemma at a and at b; the four field-product pieces; and
fma_MODE_wide: exact_fma equals fma_MODE, which closes round_fma's integer path.

exact_fma's chain built in scratch (.evidence/smt/chain-dev/exact, gen-exact.lua),
for the proposed value(): the goal exact_fma_MODE (the code, one function of the
operands' bits, equal to fma_MODE for finite nonzero operands) follows from the
core lemma in chain form, the value lemma at a and at b, the four field-product
pieces (each at the fields of value(a) and value(b)) and fma_MODE_wide. The glue
is unsat in both solvers in all three modes (3 to 6 s). With any one of its
eight facts left out it is sat in both, and so it is with a piece's exponent
not rebiased, a sign taken from the wrong operand, or the value lemma used at a
twice. The value lemma is unsat in both at once; the pieces in Bitwuzla in 3 to
5 s. The chain-form core lemma holds on the same 12 concrete inputs and runs
whole tonight with the inline one. If both are proven, exact_fma is closed up to
the code change, and round_fma's top lemma can take it for the integer path.

round_fma for every input (.evidence/smt/chain-dev/whole, gen-whole.lua): the
top lemma with the integer path's result exact_fma's code (its function and
shared functions the same text as in exact_fma's lemmas) and exact_fma_MODE
among its facts; the claim is now result = fma_MODE(a, b, c) with no input left
open. The glue is unsat in both solvers in all three modes in under a second;
without the exact_fma fact, or with it at (a, b, a), sat in both. What the whole
claim then rests on: the direct lemmas (their slow ones run tonight), the
proposed value() change, the anchors and vectors that tie each model to the
code, and crate::fma::fma taken as the IEEE fused multiply-add.

## Staged for tests/proofs (12:45, 2026-12-11)

Everything round_fma's and exact_fma's chains need is staged in .evidence/smt/stage
(not tracked), checked with the project's own scripts run directly, so that the
move after the night's commit is mechanical:

- proofs/: 43 lemma files (the chain lemmas, the IEEE 754 facts, sum_to_odd,
  round_sum and round_product with their code as functions, the abstract lemma
  with its edge piece restored, exact_fma's value, field-product pieces, core
  and goal, round_fma for every input). exact_fma_value.smt2 and
  exact_fma_decoded_product.smt2 leave tests/proofs: their value() is the old
  one.
- controls-new.lua (and controls-new.nix, 50 entries): a control the solvers
  refute for every staged lemma, the six round_sum and round_product controls
  and three form controls rewritten for the new text, and four chain controls
  (opaque drift, an opaque function naming another definition, a fact
  missing, a helper given a term that does not meet its binding). All 50 pass
  through control.sh (and lemma.sh for the rejects) with chain.lua's helper
  terms; round-sum-unordered now names its counterexample (2^-60 and 1), as it
  took over 300 s without.
- Checked: the glue of all nine chain lemmas unsat in both solvers; the pieces
  of the abstract lemmas (17, with edge) and of sum_to_odd cover every input,
  each holding inputs the others do not; every lemma's hypotheses hold for some
  input in both solvers; the dependency graph has no circle and every lemma
  without anchors is used by a chain; all 505 anchors are in the source with
  the value() patch; the round_sum and round_product vectors (820 and 800
  checks) hold against the restructured lemmas in both solvers.

The move: apply .evidence/patches/value-normalize.patch; copy chain.lua and
smtlib.lua from .evidence/smt/chain-dev/tools (helper terms, with their doc);
copy proofs/ in and remove the two old exact_fma lemmas; replace their and the
rewritten controls in controls.nix with controls-new.nix; git add the new
files; add vector families for sum_to_odd, round_fma and exact_fma
(src/proof_vectors.rs), whose lemmas say the vectors check their definitions;
build the quick steps in Nix; leave the slow ones (the abstract pieces, the
core lemmas, round_sum, sum_to_odd's near pieces, the fma links) to the night's
suite, informed by tonight's runs of the same queries.

## The move rehearsed (14:30, 2026-12-11)

The move above was carried out on a copy of the working tree
(.evidence/move-rehearsal, not tracked), with what it still lacked:

- controls.nix: .evidence/smt/stage/merge-controls.lua merges the staged
  entries into the current list (a new entry replaces the old one of its name;
  the two of the removed exact_fma lemmas leave): 66 controls,
  .evidence/smt/stage/controls-merged.nix. chain-fact-missing's comment
  rewritten for its new lemma.
- Vector families for sum_to_odd (mode any, 419 lines), exact_fma_core (300
  triples in each directed mode) and round_fma (305 triples in each), from
  src/proof_vectors/fma.rs (a submodule, so that proof_vectors.rs stays under
  500 code lines); sum_to_odd and the exact_fma module made pub(crate) for
  it. round_fma_MODE's claim line now says its definitions are what the
  vectors check. Each test counts the kinds of input its file holds: for
  sum_to_odd, sums the rounding to odd moves, exact ones and subnormal ones;
  for exact_fma, subnormal operands, subnormal or zero results and results
  that overflow; for round_fma, both sides of the main path's test and NaNs.
  Saved as .evidence/patches/fma-vectors.patch, which applies to the working
  tree alone and with the three other patches.
- Checked on the copy: the flake evaluates; 505 anchors of 52 lemmas are in
  the source; cargo test --lib passes but for the two MPFR tests that need
  check.sh (unit-tier-alone.patch); vectors.sh confirms every line of the
  three families in both solvers (sum_to_odd 9 s, exact_fma_core 5 s,
  round_fma 428 s) and each family's control is refuted.

## round_tail: what its bound rests on (14:45, 2026-12-11)

round_tail itself is two lines: `directed(s, e)` when `|e| > eps`. What needs
proof is its callers' eps: exp, exp2, exp10 and expm1 evaluate the C's accurate
double-double in round-to-nearest arithmetic (`staged`) and round it by the
sign of its tail when the tail is above 2^-84 (relative for expm1), instead of
emulating the C's directed operations one by one (about 100 cycles instead of
2400). The result equals the emulation's only if the two double-doubles are
both within 2^-84 of exp(x) on the same side of every double, which is a bound
on the error of the accurate path's polynomial and tables: observed at most
2^-102 relative on 2 x 10^7 arguments, and the staged and emulated results
agree on 6 x 10^7 (argument, mode) pairs per function. That is a test, not a
proof, and SMT cannot carry it: the claim involves exp(x) for every double x.
A proof would be an error analysis of the accurate path (the kind CORE-MATH
writes in its comments and Gappa checks), which nothing here does yet.

Under the owner's policy for shortcuts no solver proves (2026-12-09: exact
emulation in the default path, measured, and the shortcut only as an opt-in
mode labeled tested if the gap is significant), the first step is the
measurement: .evidence/variant-emulated is a copy of the working tree in
which round_tail always declines, so every directed accurate path takes the
emulation; tonight's plan benchmarks it against the working tree right after
the main benchmark (.evidence/bench/night-2026-12-11-emulated). The copy is
of the working tree at 14:35; the benchmark compares it with the tree as it
stands at 00:05, which the hold keeps unchanged.

## sinpi's scaled_test: the same gap as round_pair_scaled (15:05, 2026-12-11)

`decide` (src/sinpi/mod.rs), the directed rounding test of sin, sinpi, cospi
and tanpi's fast paths, first calls `scaled_test`, a form of
round_pair_scaled with each end of the interval one fused multiply-add. It did
not check the conditions round_pair_scaled now checks. Its lemma
(.evidence/smt/helpers/scaled-test/scaled_test_MODE.smt2: where it gives
Some(r), the C's test in the mode gives r, for every fh, fl and eps) is sat in
seconds in every mode, in Bitwuzla and in cvc5: a negative eps (upward), an eps
far below the gap at fh (downward), an fl far above fh (toward zero). The
counterexamples reproduce in Rust (`c_test` disagrees with scaled_test's
result). No input of the four functions is known to reach them, and the
oracle has found no mismatch, but nothing in the code excluded them.

Prepared (.evidence/patches/scaled-test-check.patch, applies with the four
other patches): scaled_test checks round_pair_scaled's conditions (its
constants made pub(crate)) and declines outside them, which sends the input
to decide_exact as before; the regression test
scaled_test_gives_only_the_c_tests_result holds the four counterexamples and
fails without the check. With the check as a hypothesis
(checked_MODE.smt2) Bitwuzla found no counterexample in 10 minutes per mode;
tonight Bitwuzla and cvc5 have 6 hours each. To do after the night: apply,
measure sin, sinpi, cospi and tanpi's directed modes, the suite; the lemma
with anchors, vectors and a control into tests/proofs if unsat.

## decide_exact: a lemma, and a NaN tail declined (15:30, 2026-12-11)

sin (src/sin/modes.rs, where round_pair_scaled declines: about 1 directed call
in 20) and sinpi, cospi and tanpi (src/sinpi/mod.rs) each have a
`decide_exact`: TwoSum splits fh + fl into s + e, and when |e| > eps it steps
from s by the sign of e as the mode requires. Its documentation argues on
paper that every value within eps of fh + fl then rounds to its result.

Its lemma (.evidence/smt/helpers/decide-exact/gen2.lua, ball_VARIANT_MODE):
where it gives Some(r) and eps >= 0, (1) TwoSum is exact: in binary128 both
sums are exact (rounded down and up they agree) and equal, or the binary128
sum is inexact and s, e are fh, fl; and (2) the ball [s + e - eps, s + e + eps]
lies strictly between the consecutive doubles a < b of which r is the one the
mode takes, checked by bounding (s - a) + e - eps and (b - s) - e - eps below
in binary128, rounding down (a positive lower bound proves the exact value
positive). The definition of directed rounding on an interval between two
consecutive doubles is the only step left unproven, and it is the definition.

- The code as it stands (`if e.abs() <= eps`) is refuted at once by Bitwuzla
  in every mode, each time with an infinite or NaN operand: a NaN tail passes
  `<=` as false, so it steps from a sum that is not a nearest double. No
  caller passes such operands, but nothing excluded them.
- Declining a NaN tail (`let decides = e.abs() > eps; if !decides`, a named
  boolean so that clippy's lint on negated float comparisons stays quiet):
  no counterexample in 5 minutes per mode; Bitwuzla and cvc5 (--fp-exp) get 6
  hours each tonight.
- Prepared: .evidence/patches/decide-exact-nan.patch (both copies, with
  regression tests a_tail_that_is_not_a_number_is_declined and
  decide_exact_declines_a_tail_that_is_not_a_number, which fail before the
  change).

The patches now form a chain, applied in this order and checked by applying
them one after another to a fresh copy of the working tree
(.evidence/apply-check), whose files then equal the rehearsal's:
value-normalize, fma-vectors, scaled-test-check, decide-exact-nan,
unit-tier-alone, controls-on-subset. On that copy `cargo test --lib` passes
whole: 85 passed, 0 failed, 8 ignored. fma-vectors also parenthesizes two
`x % n << 52` in proof_vectors.rs that clippy flags.

## The patch chain under the module-dependency rule (16:30, 2026-12-11)

The writing-rust rule of 2026-12-11 (Turing's note: project-owned
cross-module dependencies declared in each module's leading `use` block, no
call through a `crate::` or `super::` path, no function-local import) is
applied to the patches: sinpi's test imports `c_test`, proof_vectors.rs
imports `fma_values` (fma.rs's function, renamed from `values`) and, while it
is changed anyway, its seven older inline calls (rsqrt and cbrt through
module aliases, the rounding helpers by name). The new code is rustfmt-clean,
and so is controls-on-subset's tests/oracle/inputs.rs, which was not. The
seven patches (the six above and ca-queries) applied one after another to a
fresh copy pass `cargo test --lib` whole (85 passed, 0 failed, 8 ignored),
clippy with no warning and `cargo fmt --check`.

Left as they are: rounding.rs's five inline paths (`crate::fma::fma` and
`exact_fma::exact_fma` in round_fma and fma_edge) are on lines the round_fma
lemmas anchor, so changing them changes those lemmas and reruns hours of
solving; with the content-addressed queries, an anchor-only edit reruns
nothing, so they move after that lands.

## The night of 2026-12-11: results

Each at nice 19, 6 hours at most, on queries in .evidence (not tracked):

- round_pair (tests/proofs) in cvc5: unsat in all three modes (2.5 to 2.8
  hours). It now holds in both solvers.
- round_pair_scaled with its conditions checked: Bitwuzla unsat in all three
  modes (2.2 to 2.8 hours); cvc5 timed out.
- sinpi's scaled_test with round_pair_scaled's check (the scaled-test-check
  patch): Bitwuzla unsat in all three modes (2.4 to 2.7 hours); cvc5 timed out.
- decide_exact declining a NaN tail (the decide-exact-nan patch): Bitwuzla
  unsat in all three modes (4.1 to 5.1 hours); cvc5 (--fp-exp) timed out. Too
  slow for ./test as one query; it would join split.
- round_pair with its least eps lowered to exp2's 0x1.fdp-63: Bitwuzla unsat
  in all three modes (23 to 37 minutes). exp2's step from the C's test at
  2^-62 to it at 0x1.fdp-63: Bitwuzla unsat in all three (47 to 110
  minutes); cvc5 unsat toward zero (2.6 hours), timed out at 4 hours upward
  and downward.
- round_fma's chain batch (main path, the 48 pieces, the fma links,
  round_sum as a function, sum_to_odd's near pieces, exact_fma's core with
  the normalized value()): all 74 queries unsat.

The suite failed twice. First at clippy: two `x % n << 52` lines in
src/proof_vectors.rs, parenthesized in the patch chain but not in the working
tree. Then at the control log-fast-error-bound-narrow: with round_pair_scaled's
check, narrowing the bound passed to it alone no longer gives a wrong result
(the check declines at the one input that showed it, and the C's test with the
full bound decides). The control now narrows the bound where it is defined;
exp2-pair-eps-narrow had the same fault (its PAIR_EPS is the least eps
round_pair takes) and now narrows exp2's EPS. Both new controls fail as they
should in a local run (32 and 7678 results differ); see
docs/plan_context/directed-speed.md for the cost of the checks.

The patch chain (.evidence/patches) applied to the changed working tree on
2026-12-12: fma-vectors lost its hunk that parenthesized the two lines (the
tree has it now); the seven then apply in order, and the result is
rustfmt-clean, clippy-clean and passes the unit tests (85 passed, 8 ignored).

## round_pair_scaled and scaled_test at 2 eps and 4 units (2026-12-13)

The interval widened to 2 eps and the check at 4 units in the last place of
`|fl|` + the half gap (directed-speed.md has why, and the declines). The
lemmas are the 12-unit lemmas of tests/proofs's split form (four pieces, by
the sign bits of fh and fl) with two changes: `ULPS` 0x3cd0... (4 2^-52) and
the widening `eps + eps` (scaled_test: `w` = 2); each file's anchors name the
changed source lines.

- What had been proven before the move into tests/proofs: the same lemmas,
  unsplit, with Bitwuzla unsat in all six (round_pair_scaled 3531 to 4722 s,
  scaled_test 3752 to 4474 s, 2026-12-13); cvc5 on the whole lemmas was still
  running when the files were written (its limit 6.5 hours), so each file's
  `; solvers:` line names Bitwuzla alone, as the 12-unit lemmas' did (cvc5
  did not finish piece hp-lp of those in 40 minutes).
- Not yet run: the four pieces of each lemma, in Bitwuzla, 8 to 20 minutes
  each by the 12-unit pieces' times. The pieces are the same query as the
  whole lemma with the signs asserted, so the whole lemmas' unsat implies
  theirs; lemma.sh runs them and checks that they cover every input and each
  holds inputs the others do not (checked here, without the pieces: both
  solvers, 16 seconds for the six).
- The controls: for each lemma the check on eps dropped, the check on fh's
  exponent field dropped and the widening dropped (w = 1 for scaled_test),
  each in all three modes: 18, each sat in both solvers in 5 to 20 seconds.
  At 4 units the 12-unit lemmas' widening, 1.25 eps, is not enough: the
  lemma with it is sat in under a second (a probe of round_pair_scaled
  upward, 2026-12-12), which is why the widening is 2 eps.
- Vectors: families round_pair_scaled and scaled_test (312 lines in each mode,
  src/proof_vectors/scaled.rs), confirmed against the lemmas' definitions in
  both solvers; both ends of the check's boundary are in the files (lines with
  eps within 1% of the least, with and without a result), and the unit tests
  fail when ULPS moves by one place in either direction.

## exp2's step from PAIR_EPS to EPS (2026-12-13)

exp2 asks `round_pair` for its result at `PAIR_EPS` = 2^-62, the least eps
round_pair takes (its lemma needs it), while the C's rounding test uses `EPS`
= 0x1.fdp-63, which is smaller. A result of round_pair is the C's test's at
`PAIR_EPS` (round_pair_*.smt2). exp2's claim is that it is the C's test's at
`EPS`, so the chain needs the step: where the C's test (each addition rounded
in the mode) passes at the larger eps, it passes at the smaller with the same
result. The alternative, lowering round_pair's least eps to `EPS`, is not
taken: round_pair's code is unchanged.

- `exp2_eps_{upward,downward,towardzero}.smt2`: the step, the FALLBACK since
  2026-12-14 (see "The narrow form" below: the default proof does not use it),
  for every pair of doubles fh and fl (no hypothesis on them but the test's passing at
  `PAIR_EPS`). Proven whole on the night of 2026-12-11: Bitwuzla unsat in
  6187 s (upward), 6569 s (downward) and 2839 s (toward zero); cvc5 unsat
  toward zero in 9186 s and stopped at 4 hours (14400 s) upward and
  downward. In the suite each lemma is four pieces, the signs of fh and fl
  (the split of the 4-unit lemmas), in Bitwuzla alone; a piece is the whole
  lemma's query with the signs asserted, so the whole lemma's unsat implies
  each piece's. One piece measured: upward, fh and fl both positive, Bitwuzla
  unsat in 768 s at low priority on a loaded machine; the other pieces are
  not measured before the suite. The text is the proven text plus four
  definitions the vectors name (`passes_pair`, `result_pair`, `passes_c`,
  `result_c`) and the piece lines; the two bounds are on one line so that the
  swap control replaces both.
- `exp2_fast_{upward,downward,towardzero}.smt2`: exp2's claim, a chain lemma:
  where `round_pair::<R>(fh, fl, PAIR_EPS)` gives `Some(r)`, `c_test::<R>(fh,
  fl, EPS)` gives `Some(r)`. Since 2026-12-14 it follows from round_pair_MODE
  at eps = PAIR_EPS alone (the narrow form, below); its definitions copy
  round_pair's (eps renamed), so a difference between them leaves the glue
  sat, and its hypotheses (round_pair gives a result) hold for some input.
- Vectors: families `exp2_eps` and `exp2_fast` (620 lines per mode,
  src/proof_vectors/exp2.rs): the code's `c_test` at both bounds, and
  round_pair at `PAIR_EPS` against `c_test` at `EPS`. They include lines where
  the C's test passes only at the smaller `EPS` (the step's distance), and the
  unit tests check the claim on every sampled line. `exp2::EPS` and
  `exp2::PAIR_EPS` became `pub(crate)` for them; nothing else in exp2 changed.
- Controls: the two bounds swapped (sat in both solvers at operands given for
  cvc5, which searched over ten minutes without them) and the hypothesis
  dropped, for each lemma and mode; for the chain, the C's EPS raised to 2^-58
  (the lemma solved whole: sat in both solvers in 75 to 104 s), the chain's EPS
  changed alone (the glue is sat, which lemma.sh refuses) and round_pair's eps
  below its least (the chain's hypotheses hold for nothing).
- What the glue showed: the chain does not need the step as a lemma. With
  round_pair's fact alone (the step's line removed), Bitwuzla proves exp2's
  claim unsat in 36 s upward, 26 s downward and 13 s toward zero, because
  round_pair's `Some` confines fh to (1 + 2^-11, 2 - 2^-11) and |fl| to below
  2.441e-4, where the monotonicity is easy (cvc5 did not finish the upward one
  in 10 minutes). The step lemma is hard because it is for every pair of
  doubles. The owner chose the narrow form (2026-12-14), see below.
- `c_test` is `round_sum` in each addition, and round_sum_MODE states that this
  is the addition rounded in the mode; the lemmas here use the rounded addition
  itself, as round_pair_MODE does, and their anchors name c_test's lines.

### The narrow form and the fallback (2026-12-14)

The owner's decision: use the narrow form, and leave the longer one available
as a fallback and oracle. exp2_fast_MODE now follows from round_pair_MODE at
PAIR_EPS alone (its `; by exp2_eps_MODE` line is gone, and the two bounds sit on
one line for the swap control). Measured on the glue, nice 19, 600 s limit
(Bitwuzla 0.9.1, cvc5 1.4.2 --incremental): Bitwuzla unsat in 36 s (upward),
23 s (downward) and 11 s (toward zero); cvc5 unsat in 390 s, 143 s and 146 s.
So both solvers prove every mode in minutes and the lemma has no `; solvers:`
line. The other route measured, the step restricted to round_pair's two
conditions at PAIR_EPS (fh inside (1 + 2^-11, 2 - 2^-11), |fl| + 2 PAIR_EPS
below 2.441e-4) and glued as before, was also proven by both (Bitwuzla 7 to
23 s, cvc5 153 to 378 s, glue about 1 s) and was not taken: it adds a lemma, its
vectors and its controls for the same cost.

The general lemmas stay as the oracle. A lemma with a line `; fallback: REASON`
(exp2_eps_*) is excluded from checks.proofs, hence from ./test and `nix flake
check`; the flake discovers it by that line, together with its controls and
the vector family whose lemmas it is, and builds them as
`.#proofsFallback` (`nix build --extra-experimental-features ca-derivations
.#proofsFallback`; a single lemma or control is
`.#proofSteps.lemmas.exp2_eps_upward` and so on). checks.anchors still reads
every lemma, fallback included; every lemma, fallback included, must have a
control the solvers refute (checked when checks.proofs evaluates); and the
flake refuses a default lemma that follows from a fallback one. The fallback's
proof is the overnight job, not the suite: Bitwuzla took 2839 to 6569 s whole
per mode.

Controls of the narrow form (exp2_fast_MODE, each rejected by lemma.sh): the
two bounds swapped (round_pair then gets an eps below its least and accepts no
input: hypotheses hold for none); the hypothesis dropped; each condition of
round_pair's Some dropped from the chain's copy (`inside`, `checked`); each
constant of the copy changed (half_gap, margin, max_spread); and the earlier
EPS and PAIR_EPS drift controls. No control removes round_pair's fact and
leaves the glue sat: the claim is true by itself. Measured upward, the glue
without round_pair's fact is unsat in Bitwuzla (36 s) and cvc5 (344 s), and with
the fact at another eps (2^-61) Bitwuzla proves it in 51 s while cvc5 did not
answer in 600 s. So the narrow proof needs the fact for neither solver to
finish; it is kept because the chain should state what the claim is about (the
code round_pair's lemma is anchored to), and the controls above are what
make a drifted copy visible.

## round_div and round_scaled: what is proven and what is not (2026-12-13)

round_div's directed modes divide through integers (divide_exactly): the
significands' quotient `q` and remainder `r` (`numerator / mb`, `numerator %
mb`), `m = 2 q + sticky`, then round_scaled rounds `m 2^e` once. The claim is
that this is IEEE's quotient in the mode. Per directed mode, in tests/proofs:

- `round_div_special_MODE.smt2`: for a NaN, an infinite or a zero operand,
  `fp.div RNE a b = fp.div MODE a b` (the code returns `a / b` there). Both
  solvers, under a second. The nearest branch is the hardware's division and
  has nothing to prove.
- `round_div_range.smt2`: for finite nonzero operands and the quotient and
  remainder modeled by their defining property (numerator = q mb + r, r < mb,
  the product in 192 bits; the code's `/` and `%` on u128 satisfy it and it
  determines them), q is in [2^73, 2^127) and e is in [-2300, 2200]. Both
  solvers, 0.2 s and 3 s. This is the range round_scaled's lemmas are stated
  for, so the caller stays in it.
- `round_scaled_MODE.smt2`: for every nonzero m and e in [-2300, 2200], the
  integer model equals the exact value `(-1)^negative m 2^e` rounded in the mode
  to binary64, the value held in a format of 15 exponent bits and 129 of
  precision. cvc5 alone (--fp-exp): unsat in 203, 173 and 80 s (upward,
  downward, toward zero) at the first runs, 186, 183 and 86 s through
  lemma.sh. Bitwuzla has no floating-point format of 129 bits of precision.
  The flags round_scaled also returns are not in the claim.
- `round_div_cell_MODE.smt2`: with m = 2 q + sticky, e = E - 1 and q in the
  range, the rounding of `m 2^e` equals the rounding of the end of the cell
  `[q, q + 1) 2^E` the mode takes: q 2^E, or (q + 1) 2^E for a magnitude
  rounded up from a remainder that is not zero. cvc5: unsat in 169, 216 and
  11 s.
- `round_div_MODE.smt2` (chain): the code's result is `a / b` to nearest for a
  special operand and the cell rounding otherwise; it follows from the four
  lemmas above, with `prod`, `divrne`, `divrm`, `rscaled` and `rcell`
  uninterpreted (so no multiplier, divider or wide format is in the glue).
  The glue is unsat in cvc5 (187 s upward) and in Bitwuzla (0.07 s).
- Vectors (`round_scaled` 432 lines and `round_div` 524 lines per mode,
  src/proof_vectors/divide.rs): the definitions give the code's values, in
  cvc5. A `round_div` line also gives `ieee`, the solvers' own `fp.div` in the
  mode at those operands, and it equals the code's result at every line.
- `round_div_cuts.smt2` checks the missing interval argument separately
  in unbounded integers. Write the numerator as `N = q mb + r` where
  `0 <= r < mb`. Then `q mb <= N < (q + 1) mb`, with equality on the
  left exactly when the remainder vanishes. The lemma checks both
  inequalities and the equality case.

To see which binary64 results this admits, measure magnitudes in units of
`2^E`. Every nonnegative finite binary64 value has the form `t/d` in those
units. If its least-bit exponent is at least E, shift the significand left
and take `d = 1`. Otherwise take the significand as `t < 2^53` and use a
power of two for the denominator. This includes zero and subnormals.
The integer lemma allows any positive denominator in the second case.

For every such point, cvc5 proves both equivalences by cross multiplication.

- `t/d <= N/mb` exactly when `t/d <= q`.
- `N/mb <= t/d` exactly when `q + (r != 0) <= t/d`.

Thus the greatest eligible magnitude below or equal to the exact quotient
is unchanged by choosing the lower endpoint. The least eligible magnitude
above or equal to it is unchanged by choosing the upper endpoint, including
the case where both lack a finite upper bound. For a negative quotient,
rounding toward positive infinity uses the lower magnitude and rounding toward
negative infinity uses the upper magnitude. Rounding toward zero always reduces or
preserves magnitude.

This lemma uses mathematical integers. The chain still needs a mechanical
connection from its bit vectors to those integers and from the two comparisons
to the solvers' `fp.div` for finite nonzero operands. Current checks include the
unit tests (400,000 random pairs per mode against a reference built from the
hardware quotient, its exact remainder from one fused multiply-add and
round_sum, plus the edges) and the vectors above. Why the solvers do not
get there, measured:

- The query itself (normal operands, free or fixed exponents, the model with
  `q`, `r` hypotheses against `fp.div`): Bitwuzla timed out at 10 minutes.
  The same query in half precision (11-bit significands, 16-bit quotient
  width) is unsat in 234 s, and in single precision (24 bits) it timed out
  at 10 minutes; so the statement is the right one, and only its size is out
  of reach.
- Uniqueness of quotient and remainder alone (two pairs with q y + r = x):
  45 s at 16 bits, more than 100 s at 24. Monotonicity of the product,
  `x <= q` implies `x y <= q y`: more than 90 s at 16 by 8 bits, and
  `(x + t) y >= x y` for a free `t` more than 60 s at 75 by 53 bits (only
  distribution over a constant is rewritten). So a bracket by exact products
  (route a) meets the multiplier, and cvc5's `fp.to_real` bracket (route b,
  `fp.div RTZ` against the reals) gave no answer in 5 minutes.
- The two solvers share SymFPU's divider, a long division; relating it to a
  second formulation of the division is the same obstacle as the multipliers
  of exact_fma, without the structure that let those be rewritten to one
  `bvmul`.

The attempts are staged for a night in .evidence/proof-rounddiv/night.sh
(not tracked), and a result there would let the chain's claim be restated as
`fp.div`. Until then the chain's claim is the cell rounding.

## decide_exact: the tail by ordered Fast2Sum (2026-12-14)

The TwoSum chain of `decide_exact` (above) was proven in every link but one conjunct of the exactness of TwoSum's steps (the two sums
equal), whose pieces with |fl| > |fh| did not finish in Bitwuzla in 40 minutes. `decide_exact` (rounding/decide.rs, and its copy in
sinpi/mod.rs) now takes the tail as `round_sum` does: the operand of larger magnitude first, `e = small - (s - big)`, and decides
only for a finite sum (`e.abs() > eps && s.is_finite()`: for a finite pair whose sum overflows the tail is infinite, TwoSum's was NaN).
The chain: `decide_tail_exact` (s and e are the exact sum and error, in eight pieces by the order of the magnitudes and the signs,
223 to 417 s each in Bitwuzla, the whole lemma not finished in either solver in 10 minutes; cvc5 did not finish any piece in 10
minutes either, so the lemma is Bitwuzla alone), `decide_tail_bounded` (58 s in Bitwuzla), `decide_inside_MODE` (unchanged) and the
glue `decide_exact_MODE` (34 to 64 s). The claim is the old one. Controls: the unordered tail, the unguarded overflow, the finite
test dropped, the bound dropped, the factor 4. The vector family decide_exact (proof_vectors/decide.rs) holds both copies of the code
to the lemma's definitions; src/proof_vectors.rs was split (roots.rs, sums.rs, decide.rs).

Behavior: where TwoSum's tail was a number, the new tail is the same number (|fh| >= |fl|: solver, 252 s; a unit test compares the two on
random pairs); the new code also decides for a pair with a double of magnitude at least 2^1022 whose TwoSum tail overflowed (fh =
0x7fcffffffffffffe, fl = -DBL_MAX). The callers of sin, cos, tan, sinpi and cospi have |fh| <= 1.
