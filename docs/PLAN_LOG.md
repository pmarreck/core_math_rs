# PLAN log

Completed PLAN.md items retired by plan-retire, oldest retirement first.

## Retired 2026-12-08

- [x] [Public API and qualification] Replace the inherited atan2 and pow give-up panics with typed errors that preserve the best approximation. Test the known atan2 inputs against the oracle and its continued C conversion, and the pow failure path with a unit test. (id: 01a2541e55247806bb4de2d348f4452a, context: docs/plan_context/qualification.md, done: 2026-12-08T01:26:58.361405688-05:00, commit: b1c0474)
- [x] [Public API and qualification] Remove the stale ExNative references the import carried (src/fma.rs, tests/core-math/check.sh, tests/oracle/main.rs and oracle.c), and enforce the single FMA in the check. (id: 01a25430081f737b8b8065ab5ecc9d06, done: 2026-12-08T02:02:39.544934506-05:00, commit: 98993dc)
- [x] [Public API and qualification] Check in ./test that the library builds for every ExNative target at its baseline CPU, without assuming x86-64-v3 or FMA: x86_64 and aarch64 Linux musl, aarch64-apple-darwin, x86_64-pc-windows-gnu, aarch64-pc-windows-gnullvm and wasm32-wasip1. (id: 01a254596833780686c6e5beeeb01f9c, done: 2026-12-08T02:02:39.665168655-05:00, commit: b0ad32a)
- [x] [Public API and qualification] Move the CORE-MATH pin to upstream master 2a0cf1c8: 344 new pow.wc hard cases and a sin.wc fix, with no C change to the ported functions. (context: docs/plan_context/qualification.md, id: 01a2543007e27c519250bde06b278ee0, done: 2026-12-08T03:44:34.524436399-05:00, commit: 271c1bc)
