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
