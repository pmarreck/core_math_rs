# Intent

Give Rust users a public, complete port of
[CORE-MATH](https://core-math.gitlabpages.inria.fr/): fast, correctly rounded
math functions in every format CORE-MATH covers (binary64, binary32,
binary128, binary80, binary16 and bfloat16), in every rounding mode, with the
exception status IEEE 754 defines. ExNative is an initial downstream
consumer. The library is also usable on its own.

Why the whole of it (owner, 2026-12-08): most new low-level code will be
written by agents, and Rust is a far more correct surface for that than C;
reproducing past scientific results needs their computations to stay exact;
and AI-accelerated research multiplies the need for a correctly rounded
library that science can trust.

The aim (owner, 2026-12-12): to be the library for 100% reproducible
floating-point operations across platforms, or at least the Rust one, with
proofs beyond CORE-MATH's own to give it even higher quality.

Translate the upstream operations and constants faithfully. Preserve its
copyright and MIT notices on every translation, and gather them in NOTICE.
Build the upstream C code as an independent test oracle. The Rust package
depends on Rust code only.

Verify every function against the pinned upstream reference, including hard
rounding cases, special values, deterministic random cases (exhaustively
where the format allows), every rounding mode, and both hardware and software
fused multiply-add. Stay within 10% of the C's throughput and latency on one
and twelve cores, with matched inputs.

Be as fast as possible and as correct as possible (owner, 2026-12-12). Where
the two conflict, correctness wins, and speed stays the aim: a check that
correctness needs is kept even when it costs speed, and the work goes on to
make it cheaper (a proof that covers more inputs, a cheaper test proven to
give the same answers) rather than dropping it.

Select the rounding mode explicitly and compute the final rounding on the
bits: Rust assumes round-to-nearest, so a function never depends on a
hardware mode the caller set. Report the exception status explicitly for the
same reason. Return a typed error if the accurate path cannot establish
correct rounding.

Be as strict as we are capable of being (owner, 2026-12-09): this library
will underlie many other important things. Where the port's correctness rests
on reasoning of its own (a rounding decision that is not the C's operation
emulated exactly, such as a cheaper test or a shortcut), that reasoning is
machine-checked for every input it covers (SMT with IEEE 754 floating-point
theory, by two independent solvers, Bitwuzla and cvc5, in ./test), with its
preconditions checked at run time where they are not proven, and anything not
yet proven is labeled so. What the project states as fact, in its documents,
commits and reports to others, is what it has shown; reasoning not yet shown
is labeled as such. The default, correctly rounded path rests only on proofs
and on exact emulation of the C: a shortcut that cannot be proven is replaced
there by exact emulation, and is offered, where its speed matters, only as an
opt-in mode labeled tested, not proven (owner, 2026-12-09). Claims come in
three tiers, each named as such: proven (both solvers, every input covered),
exhaustively checked (every input of a format), and tested (no mismatch in N
inputs drawn from a stated distribution, so a failure rate below 3/N at 95%
confidence for that distribution, and nothing about any one input).

The same rule applies to functions of one argument, including binary32,
binary16 and bfloat16. Exhaustive comparisons supplement exact emulation or
a proof. For `exp`, offer only correctly rounded modes. Keep the 10% goal
for `log` in every mode and use CPU time or retired instructions on a quiet
machine for performance decisions (owner, 2026-12-17).

Where a significant trade-off between two dimensions remains after measuring
(for example speed against correct rounding), the library's users make it
themselves by selecting a mode, rather than the library choosing for them
(owner, 2026-12-08). Correctly rounded results stay the default. Follow [PLAN.md](PLAN.md) and
[docs/plan_context/full-port.md](docs/plan_context/full-port.md).
