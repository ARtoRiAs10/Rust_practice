# AUDIT — Rust_practice (SKILL.md Phase 0, Module G: Library/CLI)

Detected: **Rust CLI/library** (evidence: `Cargo.toml`, `src/main.rs`+`src/lib.rs`,
template README from a Rust course). The remote repo was effectively the
upstream course template (MIT, placeholder tests, build-only CI) plus an
uncommitted in-progress text-processing toolkit in the working tree.

## Findings
- **P1** Template identity: README/LICENSE/Cargo metadata still described the course template (MIT, another author) → replaced with this project's own identity, GPL-3.0-or-later per maintainer instruction.
- **P1** `Box::leak` in CLI arg parsing to manufacture `&'static str` file paths → owned `Option<String>`; clippy `-D warnings` clean.
- **P1** CI ran only `cargo build` (no tests/lint/fmt) and pinned a 2021-era setup action → new CI: fmt check, clippy `-D warnings`, `cargo test`, release build, bench, `cargo audit` job.
- **P2** `Cargo.lock` gitignored although this ships a binary → lockfile now committed (reproducible builds); `.gitignore` slimmed to `/target` etc.
- **P2** Empty `benchmarks/` and `docs/` dirs; bench example sized to not finish → per-size adaptive bench (see BENCHMARKS.md), `docs/ARCHITECTURE.md` added.
- **P2** No SECURITY/CHANGELOG/CONTRIBUTING/dependabot → added.

## Fixed (this pass)
Text toolkit (`tokenize`, `frequencies`/`top_k`, Flesch `readability`, `dedupe_lines`, `stats`) + CLI (`freq|readability|dedupe|stats`, `--json`, `--top-k`, stdin/file, exit code 2 on usage/IO errors) was already drafted in the working tree; this pass hardened and shipped it: 13 tests (10 TDD integration incl. a real CLI subprocess test + 3 BDD scenarios mirroring `tests/features/text_processing.feature`), fmt/clippy clean, release bench measured (47.4× at largest corpus).

Gates: fmt ✓ | clippy -D warnings ✓ | cargo test 13 ✓ | release bench ✓ | cargo audit — CI job (0 runtime deps, so attack surface is std only)
Needs human: none blocking. Optional: publish to crates.io (name/metadata ready; `cargo publish` needs a crates.io token).
