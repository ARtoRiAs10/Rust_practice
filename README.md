# Rust_practice — text-processing toolkit (std-only Rust lib + CLI)

A Rust practice repo built into a production-grade, zero-dependency text toolkit: tokenize, word frequencies (deterministic top-k), Flesch readability, line dedupe, and text stats — as a library (`src/lib.rs`) and a CLI (`src/main.rs`). Originally a course template; now this project's own code, tests, CI, and benchmarks.

## Quick start
```bash
cargo build --release
echo "the quick brown fox jumps over the lazy dog the fox runs" | ./target/release/rust-practice freq --top-k 3
# 3	the / 2	fox / 1	brown ...
./target/release/rust-practice readability README.md
./target/release/rust-practice dedupe < file.txt
./target/release/rust-practice stats --json < file.txt
```

## Tests & benchmarks
```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test                                      # 13 tests: TDD integration + BDD (Gherkin)
cargo run --release --example bench             # naive vs HashMap counting
```

## Benchmark results (measured — full table in [BENCHMARKS.md](BENCHMARKS.md))
| Corpus | Naive | HashMap (production) | Speedup |
|---|---|---|---|
| 10k tokens / 100 vocab | 0.0030 s | 0.0008 s | **3.9×** |
| 50k tokens / 1k vocab | 0.1074 s | 0.0062 s | **17.4×** |
| 100k tokens / 5k vocab | 0.7317 s | 0.0155 s | **47.4×** |

## What improved — X improved Y by doing Z
| X (before) | Improved Y (after) | By doing Z |
|---|---|---|
| Course-template repo (placeholder tests, build-only CI, MIT/another author) | Own production identity | Wrote real lib+CLI, GPL-3.0-or-later, README/AUDIT/SECURITY/CHANGELOG, full CI (fmt/clippy/test/bench/audit) |
| Linear-search frequency counting O(tokens×vocab) | **47.4× faster** at 100k tokens | `HashMap` counting O(tokens) in `frequencies`; naive kept only as labelled bench baseline |
| Bench example that never finishes (50k vocab × 200k tokens × 20 iters of quadratic code) | Repeatable per-size bench | Adaptive corpus/iterations in `examples/bench.rs` |
| `Box::leak` to fake `&'static str` CLI paths | Owned, clippy-clean arg parsing | `Option<String>` file arg in `src/main.rs` |
| No Book-topic practice material (template only) | **20 chapters × (notes + 2–5 code files each), all verified** | `practice/ch01…ch20/` from the public Rust Book: per-topic README + std-only exercises (**50 .rs files**), `./scripts/check_practice.sh` green (49 run/test + ch.20 server curl-verified) |
| 0 real tests | **13 tests** (TDD + BDD) + 50 practice files | Integration incl. CLI subprocess test; Gherkin scenarios in `tests/features/` mirrored in `tests/bdd.rs`; deterministic tie-breaking (count desc, word asc) makes output testable |

## Rust Book practice — topic by topic (the name, justified)
`practice/` mirrors [The Rust Book](https://doc.rust-lang.org/book/) chapter by chapter: `practice/ch01-getting-started/` … `practice/ch20-web-server/`, each with a learning-material README (book links, key concepts, pitfalls) and that topic's runnable code. That topic-by-topic practice structure is exactly what the repo name `Rust_practice` claims — see [practice/README.md](practice/README.md) for the full chapter→code index. Verify all of it with `./scripts/check_practice.sh` (compiles+runs every file; CI runs it too).

## Architecture
Std-only lib + thin CLI; pure functions in `src/lib.rs`, all I/O in `src/main.rs`. Diagram and design notes: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

```mermaid
flowchart LR
  CLI["main.rs<br/>args · stdin/file · exit codes"] --> LIB["lib.rs<br/>tokenize · frequencies · readability · dedupe · stats"]
  LIB --> STD["std HashMap/HashSet"]
```

## Deployment
A CLI/library needs no server deployment: build with `cargo build --release` (lockfile committed, reproducible) or `cargo install --path .`. CI builds the release binary on every push/PR. Publishing to crates.io is one `cargo publish` away (needs a maintainer token — see AUDIT.md).

## Docs & license
[AUDIT.md](AUDIT.md) · [BENCHMARKS.md](BENCHMARKS.md) · [SECURITY.md](SECURITY.md) (OWASP) · [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [CHANGELOG.md](CHANGELOG.md)
License: **GPL-3.0-or-later** (see [LICENSE](LICENSE)).
