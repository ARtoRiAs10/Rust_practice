# Changelog

## 1.1.0
- Shipped the text-processing toolkit as lib + CLI: `freq` (deterministic top-k), `readability` (Flesch ease), `dedupe`, `stats`; `--json` output; stdin or file input.
- Replaced course-template identity (README/LICENSE/CI) with this project's own; license GPL-3.0-or-later.
- Tests: 13 (10 TDD integration incl. CLI subprocess, 3 BDD scenarios from `tests/features/text_processing.feature`).
- CI: fmt + clippy `-D warnings` + tests + release bench + cargo audit. Benchmark: HashMap counting **47.4×** faster than naive linear search at 100k tokens/5k vocab.
- Fixed `Box::leak` in arg parsing (owned strings).
