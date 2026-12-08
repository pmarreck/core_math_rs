# Intent

Give Rust users a public port of [CORE-MATH](https://core-math.gitlabpages.inria.fr/)
for fast, correctly rounded binary64 transcendental functions. ExNative is an
initial downstream consumer. The library is also usable on its own.

Translate the upstream operations and constants faithfully. Preserve its
copyright and MIT notices on every translation. Build the upstream C code as
an independent test oracle. The Rust package depends on Rust code only.

Verify the 20 imported functions against the pinned upstream reference, including
hard rounding cases, special values, deterministic random cases, and both hardware
and software fused multiply-add. Target x86-64-v3 for the initial Nix package.
Measure near-C throughput and latency with matched inputs on one and twelve cores.

Return a typed error if the accurate path cannot establish correct rounding.
The initial import preserves the legacy behavior for comparison while this API is
developed. Follow [PLAN.md](PLAN.md) for qualification and integration work.
