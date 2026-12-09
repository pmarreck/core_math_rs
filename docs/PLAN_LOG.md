# PLAN log

Completed PLAN.md items retired by plan-retire, oldest retirement first.

## Retired 2026-12-08

- [x] [Public API and qualification] Replace the inherited atan2 and pow give-up panics with typed errors that preserve the best approximation. Test the known atan2 inputs against the oracle and its continued C conversion, and the pow failure path with a unit test. (id: 01a2541e55247806bb4de2d348f4452a, context: docs/plan_context/qualification.md, done: 2026-12-08T01:26:58.361405688-05:00, commit: b1c0474)
- [x] [Public API and qualification] Remove the stale ExNative references the import carried (src/fma.rs, tests/core-math/check.sh, tests/oracle/main.rs and oracle.c), and enforce the single FMA in the check. (id: 01a25430081f737b8b8065ab5ecc9d06, done: 2026-12-08T02:02:39.544934506-05:00, commit: 98993dc)
