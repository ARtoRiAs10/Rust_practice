# Chapter 6: Enums and Pattern Matching — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Enum definitions](https://doc.rust-lang.org/book/ch06-enums-ch06-01-definitions.html)
- [Option](https://doc.rust-lang.org/book/ch06-enums-ch06-02-option.html)
- [Match control flow](https://doc.rust-lang.org/book/ch06-enums-ch06-03-if-let.html)

## Key concepts
- Enums model sets of variants with payloads; methods via `impl`.
- `Option<T>` replaces null: `Some/None`, handled with `match`.
- `if let` / `let else` for single-pattern cases.

## Exercises (this topic's code)
- `enums.rs` — run: `rustc --edition 2021 practice/ch06-enums/enums.rs -o /tmp/p && /tmp/p`

- `if_let.rs` — run: `rustc --edition 2021 practice/ch06-enums/if_let.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Exhaustiveness: `match` on enums must cover every variant — the compiler enforces it.
- Prefer `Option` over sentinel values like `-1`/`""`.
