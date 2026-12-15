# Chapter 3: Common Programming Concepts — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Variables and Mutability](https://doc.rust-lang.org/book/ch03-common-concepts-ch03-01-variables-and-mutability.html)
- [Data Types](https://doc.rust-lang.org/book/ch03-common-concepts-ch03-02-data-types.html)
- [Functions](https://doc.rust-lang.org/book/ch03-common-concepts-ch03-03-how-functions-work.html)
- [Comments](https://doc.rust-lang.org/book/ch03-common-concepts-ch03-04-comments.html)
- [Control Flow](https://doc.rust-lang.org/book/ch03-common-concepts-ch03-05-control-flow.html)

## Key concepts
- `let` is immutable by default; `let mut` opts in; shadowing (`let x = ...` again) creates a new variable.
- Scalars: integers, floats, bool, char. Compounds: tuple, array (fixed size, stack).
- Functions: typed params/returns; last expression = return value (no `return` needed).
- `if` is an expression; `loop`+`break <value>`, `while`, `for` over ranges.

## Exercises (this topic's code)
- `variables.rs` — run: `rustc --edition 2021 practice/ch03-common-concepts/variables.rs -o /tmp/p && /tmp/p`
- `data_types.rs` — run: `rustc --edition 2021 practice/ch03-common-concepts/data_types.rs -o /tmp/p && /tmp/p`
- `control_flow.rs` — run: `rustc --edition 2021 practice/ch03-common-concepts/control_flow.rs -o /tmp/p && /tmp/p`

- `functions.rs` — run: `rustc --edition 2021 practice/ch03-common-concepts/functions.rs -o /tmp/p && /tmp/p`

- `comments.rs` — run: `rustc --edition 2021 practice/ch03-common-concepts/comments.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Shadowing can change type; `mut` cannot.
- Integer overflow panics in debug, wraps in release — it is not defined behaviour to rely on.
