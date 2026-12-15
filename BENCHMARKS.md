# Benchmarks — Rust_practice

Reproduce: `cargo run --release --example bench` (release profile: opt-level 3, LTO, codegen-units 1).

## What was done and what improved (measured 2026-12-15, release build)

Word-frequency counting: naive linear search (kept as `frequencies_naive`)
vs production `HashMap` path (`frequencies`). Synthetic corpora of
`word{i % distinct}` tokens, per-iteration means:

| Tokens | Distinct vocab | Naive / iter | HashMap / iter | Speedup |
|---|---|---|---|---|
| 10,000 | 100 | 0.0030 s | 0.0008 s | **3.9×** |
| 50,000 | 1,000 | 0.1074 s | 0.0062 s | **17.4×** |
| 100,000 | 5,000 | 0.7317 s | 0.0155 s | **47.4×** |

Interpretation: the naive counter is O(tokens × distinct); the HashMap path
is O(tokens). The gap grows with vocabulary size — at 5k distinct words the
production path is **47.4× faster** (−97.9% time). At tiny vocabularies the
gap is small, which is exactly why the corpus scales vocabulary.

Also fixed during benchmarking: the original bench design (50k distinct ×
200k tokens × 20 iterations of the quadratic baseline) does not finish in
reasonable time; corpus/iteration counts were rescaled per size (see
`examples/bench.rs`) so the measurement is honest and repeatable.

| Other gate | Before (template) | After |
|---|---|---|
| Tests | template placeholder only | **13 passing** (10 TDD integration incl. CLI subprocess + 3 BDD scenarios) |
| fmt/clippy | build-only CI | `cargo fmt --check` ✓, `cargo clippy -D warnings` ✓ in CI |
