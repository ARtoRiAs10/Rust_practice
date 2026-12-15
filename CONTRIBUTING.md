# Contributing

```bash
cargo fmt --check          # formatting (rustfmt)
cargo clippy --all-targets -- -D warnings
cargo test                 # TDD integration + BDD scenarios
cargo run --release --example bench
make check                 # all of the above via Makefile
```

Keep the lib std-only and pure (I/O only in `main.rs`); add a test next to every behaviour change — BDD scenarios live in `tests/features/` with mirrors in `tests/bdd.rs`. GPL-3.0-or-later.
