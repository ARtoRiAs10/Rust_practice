# Chapter 14: More About Cargo — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Release profiles](https://doc.rust-lang.org/book/ch14-cargo-ch14-01-release-profiles.html)
- [Publishing crates](https://doc.rust-lang.org/book/ch14-cargo-ch14-02-publishing-crates.html)
- [Workspaces](https://doc.rust-lang.org/book/ch14-cargo-ch14-03-cargo-workspaces.html)
- [Installing binaries](https://doc.rust-lang.org/book/ch14-cargo-ch14-04-installing-binaries.html)
- [Extending Cargo](https://doc.rust-lang.org/book/ch14-cargo-ch14-05-extending-cargo.html)

## Key concepts
- Profiles (debug/release) tweak opt-level/LTO/debug — this repo's `Cargo.toml` release profile is the worked example.
- `cargo publish`, workspaces (shared lockfile/target), `cargo install --path .` for local binaries.
- Publishing needs a crates.io account/token (documented, not faked).

## Exercises (this topic's code)
- `profiles.rs` — run: `rustc --edition 2021 practice/ch14-cargo/profiles.rs -o /tmp/p && /tmp/p`

- `release_profiles.rs` — run: `rustc --edition 2021 practice/ch14-cargo/release_profiles.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- `debug = true` in release bloats binaries but keeps symbols — a size/debuggability trade.
- Workspace members share one `Cargo.lock`; changes bump together in lockfile terms.
