# Chapter 1: Getting Started — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Installation](https://doc.rust-lang.org/book/ch01-getting-started-ch01-01-installation.html)
- [Hello, World!](https://doc.rust-lang.org/book/ch01-getting-started-ch01-02-hello-world.html)
- [Hello, Cargo!](https://doc.rust-lang.org/book/ch01-getting-started-ch01-03-hello-cargo.html)

## Key concepts
- `rustc` compiles one file; `cargo` manages packages (crates), builds, tests, docs.
- A package needs `Cargo.toml`; `cargo run` = build + execute; `cargo build --release` optimises.
- This repo's toolkit (`src/`, `Cargo.toml` at root) is the Cargo-side example for the whole book.

## Exercises (this topic's code)
- `hello_world.rs` — run: `rustc --edition 2021 practice/ch01-getting-started/hello_world.rs -o /tmp/p && /tmp/p`

- `debugging.rs` — run: `rustc --edition 2021 practice/ch01-getting-started/debugging.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- `cargo new` refuses a non-empty dir — that's why this repo started from a template.
- Debug vs release binaries differ hugely in speed (see BENCHMARKS.md).
