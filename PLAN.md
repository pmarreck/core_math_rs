# PLAN

## Public API and qualification

- [ ] Replace the inherited atan2 and pow give-up panics with typed errors that preserve the best approximation. Test the known atan2 inputs and the pow failure path against the oracle. (id: 01a2541e55247806bb4de2d348f4452a)
- [ ] Track the upstream atan2 worst-case fix and port it from the pinned source. Verify the original reproducer and the full oracle suite. (id: 01a2541e555f747190471fe6bb29bace)
- [ ] Qualify near-C latency and throughput on one and twelve physical cores using matching result digests. (id: 01a2541e559a7c0489506b31e066d2d2)
- [ ] Coordinate the first pinned downstream integration with ExNative. (id: 01a2541e55d57312b00dc482f1061412)
