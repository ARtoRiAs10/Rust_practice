# Chapter 7: Managing Growing Projects — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Packages and Crates](https://doc.rust-lang.org/book/ch07-packages-ch07-01-packages-and-crates.html)
- [Modules](https://doc.rust-lang.org/book/ch07-packages-ch07-02-defining-modules-to-control-scope.html)
- [Paths](https://doc.rust-lang.org/book/ch07-packages-ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html)
- [Bringing Paths into Scope](https://doc.rust-lang.org/book/ch07-packages-ch07-04-bringing-paths-into-scope.html)

## Key concepts
- Crate = binary or library; package = one-or-more crates + `Cargo.toml`.
- Modules (`mod`, `pub`), paths (`crate::`, `super::`), `use` imports, `pub use` re-exports.
- Convention in real projects (this repo): `src/lib.rs` declares `pub mod`s, `src/main.rs` is thin.

## Exercises (this topic's code)
- `modules.rs` — run: `rustc --edition 2021 practice/ch07-packages/modules.rs -o /tmp/p && /tmp/p`

- `restaurant.rs` — run: `rustc --edition 2021 practice/ch07-packages/restaurant.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Private by default: a module's items are invisible outside unless `pub`.
- `use` brings a name into scope for this file only — it never changes actual visibility.
