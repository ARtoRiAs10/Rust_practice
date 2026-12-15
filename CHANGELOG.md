# Changelog

## 1.3.0
- Expanded practice code coverage: every chapter now has ≥2 code files (50 `.rs` files total, was 26) — added per-section/topic exercises (e.g. ch.7 `restaurant.rs`, ch.15 `refcell_messenger.rs`, ch.16 `scoped_threads.rs`/`multi_producer.rs`, ch.19 `macros.rs`/`type_alias.rs`, ch.20 `http_parsing.rs`). `./scripts/check_practice.sh` green over all 50 (49 run/test + server compile-only, curl-verified).

## 1.2.0
- Added `practice/`: Rust Book topic-by-topic learning material + code — `ch01-getting-started` … `ch20-web-server`, each folder = README (book links, concepts, pitfalls) + runnable std-only exercise files (26 files). Index in `practice/README.md`; `./scripts/check_practice.sh` compiles/runs/tests all of them and runs in CI. This justifies the repo name: practice organised by topic, exactly as the Book orders them.

## 1.1.0
- Shipped the text-processing toolkit as lib + CLI: `freq` (deterministic top-k), `readability` (Flesch ease), `dedupe`, `stats`; `--json` output; stdin or file input.
- Replaced course-template identity (README/LICENSE/CI) with this project's own; license GPL-3.0-or-later.
- Tests: 13 (10 TDD integration incl. CLI subprocess, 3 BDD scenarios from `tests/features/text_processing.feature`).
- CI: fmt + clippy `-D warnings` + tests + release bench + cargo audit. Benchmark: HashMap counting **47.4×** faster than naive linear search at 100k tokens/5k vocab.
- Fixed `Box::leak` in arg parsing (owned strings).
