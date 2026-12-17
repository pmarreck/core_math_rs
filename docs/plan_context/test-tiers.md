# Test-suite cost and tiers

A read-only audit of the suite (2026-12-11, an inbox note from another agent,
at the owner's request) measured where the time goes and proposed tiers. This
file keeps what was checked against the repository and what follows from it.

## What the audit found, and what was checked here

- Checked: `cargo test --lib` fails outside `tests/core-math/check.sh`. The two
  tests in `src/atan2/known.rs` (`the_table_matches_mpfr` and
  `upstreams_exceptional_families_give_mpfrs_result`) panic without
  `CORE_MATH_MPFR_ATAN2`, which only `tests/core-math/oracle-build.sh` sets. The
  other 78 lib tests pass in about 1.4 s once built.
- Checked: 481 controls (440 `control`, 41 `unit_control`). Each `control` copies
  the crate, mutates one place, and runs one oracle test by `--exact`: a full
  sweep of about 12 to 25 million inputs, to show the test catches the mutation.
- Checked: `RANDOM_PER_KIND` is 4,000,000 (3 kinds), and `Inputs::build` runs
  separately in `compare.rs` and `status.rs`, so the base, mode and status tests
  of one function each regenerate the same inputs.
- Reported by the audit (Mechatron's log): two cold CI runs stopped at the
  30-minute job budget on 2026-12-09. The commits were documentation only, so
  the cache was cold for another reason. Cached runs pass in 2 to 20 s.

## Conclusions

- Controls on a subset lose no evidence. A control claims that the oracle test,
  as the suite runs it, fails on the mutated crate. If the mutated crate gives a
  wrong result on a subset of the suite's inputs, it gives the same wrong result
  in the full sweep, because each input is compared on its own. So a control can
  run on the worst cases, the special values and a prefix of the same random
  stream, as long as that set is a subset of the full one. A mutation the subset
  misses makes the control fail loudly (it is never a false pass); such a
  control keeps the full set or gains a directed input. Measure the suite's time
  before and after.
- The two MPFR tests belong with the tests that need built programs. Moving them
  out of the plain `cargo test --lib` run must not let them go silently unrun:
  `check.sh` has to run them by exact name and fail unless both ran and passed.
- Shared inputs across tests save little: the cost is the C oracle and the port
  on each input in each mode, which sharing does not remove, and caching the
  inputs of 29 functions at once would hold several GB. Measure before doing it.
- A per-push tier with fewer random inputs (the audit's R1 and R3) changes what
  a push verifies. The project's rule is one complete `./test` before every code
  commit, so this concerns CI's budget only, and it is the owner's decision.

## Prepared (2026-12-11), to apply after the night's commit

Both changes are patches in .evidence/patches (not tracked), each checked as
below and reverted, so that the night's suite runs on the tree it was planned
for.

- unit-tier-alone.patch: the two atan2::known tests that need the MPFR program
  are `#[ignore = "needs the MPFR program ..."]`; check.sh runs both by exact
  name with `--ignored` in each FMA mode, requires `2 passed; 0 failed; 0
  ignored`, and appends their output to the log that verify_atan2 reads (it
  already requires the exact lines they print). Checked: `cargo test --lib`
  alone gives 78 passed, 7 ignored; the two by name with the MPFR program
  built in scratch give both lines verify_atan2 expects and the result line
  the new grep wants.
- controls-on-subset.patch: Inputs::build keeps the first N random inputs of
  each kind when CORE_MATH_CONTROL_RANDOM is set (the full stream generated
  as before, then cut, so the values are the full set's), and asserts the
  10 million otherwise; lib.sh's `control` sets it to 20,000 for its one run.
  A unit test of the cut. Measured in scratch with the C oracle built from the
  pin: exp's base test 9.1 s full, 1.6 s on the subset (13.7 million inputs
  to 1.7 million); pow's 34 s to 15.9 s (its 12 million special inputs stay);
  a control's rebuild of the altered crate is about 4 s. Five of exp's
  controls (a table entry one ulp off, the split without fma, the tiny
  argument's plain sum upward, round_fma without its low part, the status
  underflow threshold) each fail on the subset with 6,214 to 263,353 wrong
  results, in about 6 s each where the full sweep takes about 13. The night's
  suite after it shows every control.

## Content-addressed derivations (an option, not yet weighed)

Since 2026-12-11 the CI host's Nix daemon permits the experimental
`ca-derivations` feature, opt-in per derivation (`__contentAddressed = true;
outputHashMode = "recursive"; outputHashAlgo = "sha256";`, no `outputHash`).
What it can buy here is early cutoff: a stage whose inputs changed but whose
output did not leaves its dependents cached. It does nothing for a run with
nothing cached, and the costly stages (the oracle passes and controls) depend
on the compiled crate, which changes with any source edit. Candidates are
stages fed by a broad source filter but with stable output, such as the C
oracle build or generated inputs. Weigh it after the measurement in the PLAN
item says where the cold time goes. CI's operator asks that a project keep
its current route as the default until it has shown both reuse of an
unchanged output and a rebuild on a changed one, on every evaluator and
builder it uses; only the CI host itself is qualified so far.

### The opt-in, prepared and qualified locally (owner's order, 2026-12-11)

The stage that pays is the lemmas' queries. Each lemma of tests/proofs gets a
derivation that strips the comment lines no script reads, and the solver
steps (lemma.sh, the chains' used lemmas, vectors.sh) read that query
instead of the file. lemma.sh, chain.lua, form.lua and vectors.sh read
`; claim` (as a mark only), `; piece`, `; by`, `; opaque` and `; solvers:`.
checks.anchors and the controls keep reading the lemmas themselves. The
query is floating content-addressed, so an edit to a lemma's prose or
anchors gives the same query, and the step that solves it (hours, for some of
the fma chains) is reused. One switch in flake.nix (`contentAddressed`)
turns it off and leaves the attributes out. legacyPackages.proofSteps exposes
each step for a focused build. Saved as .evidence/patches/ca-queries.patch
(flake.nix and ./test, which passes `--extra-experimental-features
ca-derivations`).

Qualified on this machine, local daemon, substitution and remote builders
off, on exact_fma_value:

- a fresh build built the query and the step;
- a comment-only edit rebuilt the query to the same output path and did not
  rebuild the step;
- a definition edit gave a new query, and the step was rebuilt and passed;
- `nix path-info --offline`, the push gate's query, answers for the
  dependent step once it is built.

Two routes are not yet qualified, so it is not landed:

- Every client that evaluates checks.test needs the feature. Without it,
  evaluation fails ("experimental Nix feature 'ca-derivations' is disabled").
  The system nix.conf lists it, but the owner's user nix.conf sets
  `experimental-features = nix-command flakes`, which replaces that list for
  the owner's own commands, the push gate's included. The fix belongs to that
  shared config, or to the gate.
- CI: qualified. The mechatron-prime agent (15:57): Thelio's Linux CI worker runs
  with its own config home and inherits the system feature list, so no
  manifest field or flag is needed; exact-commit Linux CI is the end-to-end
  check once landed.

## Controls in lanes (2026-12-13)

The controls ran one at a time: about 708 of them, each a copy of the crate,
a 4-second rebuild and one oracle test (single-threaded: one C subprocess),
for most of the suite's 1.5 to 3 hours. Now `control` and `unit_control`
queue their run as they are declared, and `run_controls` (lib.sh) runs the
queue in 8 fixed lanes, each with its own target directories; the lines are
printed in the order of declaration, and a failure stops every lane before
its next control and reports the first failure in that order. The lane count
is fixed, not taken from the cores, because the kept logs name the target
directory. A control of the runner itself (fake jobs that end out of order,
and one that fails) runs when lib.sh is sourced.

Measured on a quiet machine with the oracles prebuilt
(.evidence/par-test/run.sh, the controls of exp, cbrt and rsqrt): 67
controls, 420 s of control time, 57 s of wall time (7.3 times faster), all
failing as they should, their lines in the order of declaration. The full
suite's time with lanes is measured on the night of 2026-12-13.
