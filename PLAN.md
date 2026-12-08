# PLAN

## Public API and qualification

- [x] Replace the inherited atan2 and pow give-up panics with typed errors that preserve the best approximation. Test the known atan2 inputs against the oracle and its continued C conversion, and the pow failure path with a unit test. (id: 01a2541e55247806bb4de2d348f4452a, context: docs/plan_context/qualification.md, done: 2026-12-08T01:26:58.361405688-05:00, commit: b1c0474)
- [ ] Track the upstream atan2 worst-case fix and port it from the pinned source. Verify the original reproducer and the full oracle suite. (id: 01a2541e555f747190471fe6bb29bace)
- [ ] Make every function at least as fast as the CORE-MATH C (owner request 2026-12-08) in latency and throughput on one and twelve physical cores, with matching result digests, and no slower than the imported port. (id: 01a2541e559a7c0489506b31e066d2d2, context: docs/plan_context/qualification.md)
- [ ] Coordinate the first pinned downstream integration with ExNative. (id: 01a2541e55d57312b00dc482f1061412)
- [ ] Move the CORE-MATH pin to upstream master 2a0cf1c8: 344 new pow.wc hard cases and a sin.wc fix, with no C change to the ported functions. (context: docs/plan_context/qualification.md, id: 01a2543007e27c519250bde06b278ee0)
- [ ] Remove the stale ExNative references the import carried (src/fma.rs, tests/core-math/check.sh, tests/oracle/main.rs and oracle.c). (id: 01a25430081f737b8b8065ab5ecc9d06)
- [ ] Question for upstream and ExNative: should the 18 atan2 give-up inputs that are decided in round-to-nearest (near a double, not a midpoint) return Ok instead of RoundingUnproven? It departs from the C, so it waits on upstream or an explicit decision. (blocker: upstream CORE-MATH or ExNative decision, context: docs/plan_context/qualification.md, id: 01a25455543b7a1497c320421458259a)
