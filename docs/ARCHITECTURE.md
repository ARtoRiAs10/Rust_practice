# Architecture — rust-practice

Std-only Rust binary crate with a library + CLI (`src/lib.rs`, `src/main.rs`); zero runtime dependencies.

```mermaid
flowchart LR
  CLI["src/main.rs<br/>arg parse, stdin/file I/O, exit codes"] --> LIB["src/lib.rs<br/>tokenize · frequencies · top_k · readability · dedupe_lines · stats"]
  LIB --> STD["std HashMap / HashSet"]
  TEST["tests/test_main.rs (TDD integration)<br/>tests/bdd.rs + features/*.feature (BDD)"] --> LIB
  BENCH["examples/bench.rs"] --> LIB
```

Design notes:
- Pure functions over `&str` in the lib; all I/O in `main.rs`. This is what makes the TDD/BDD suites hermetic (one subprocess CLI test only).
- Deterministic output: frequency ties broken alphabetically (`sort_by count desc, word asc`) — no HashMap iteration-order leakage.
- CLI arg parsing owns its strings (`Option<String>`); an earlier draft used `Box::leak` to fabricate `&str` lifetimes — removed (works, but leaks and obscures ownership).
- `frequencies_naive` (linear search) is retained **only** as the benchmark baseline, clearly documented as such; production path is `HashMap`.
