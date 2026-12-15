# Chapter 18: Patterns and Matching — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [All pattern places](https://doc.rust-lang.org/book/ch18-patterns-ch18-01-all-the-places-for-patterns.html)
- [Refutability](https://doc.rust-lang.org/book/ch18-patterns-ch18-02-refutable-and-irrefutable-patterns.html)
- [Wildcards](https://doc.rust-lang.org/book/ch18-patterns-ch18-03-pattern-syntax.html)

## Key concepts
- Patterns everywhere: `let`, `match`, `if let`, `while let`, `for`, function params.
- Refutable vs irrefutable; `let ... else` for early divergence.
- `_`, `..`, ranges, guards (`if` in match arms), `@` bindings.

## Exercises (this topic's code)
- `patterns.rs` — run: `rustc --edition 2021 practice/ch18-patterns/patterns.rs -o /tmp/p && /tmp/p`

- `match_guards.rs` — run: `rustc --edition 2021 practice/ch18-patterns/match_guards.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- `if let` silently ignores non-matches — great for one case, dangerous for many.
- Guards can make arms non-exhaustive-looking to the checker; keep them simple.
