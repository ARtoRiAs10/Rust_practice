# Chapter 19: Advanced Features — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Unsafe Rust](https://doc.rust-lang.org/book/ch19-advanced-ch19-01-unsafe-rust.html)
- [Advanced traits](https://doc.rust-lang.org/book/ch19-advanced-ch19-02-advanced-traits.html)
- [Type aliases/never/DST](https://doc.rust-lang.org/book/ch19-advanced-ch19-03-advanced-types.html)
- [Macros](https://doc.rust-lang.org/book/ch19-advanced-ch19-04-advanced-functions-and-closures.html)

## Key concepts
- `unsafe` blocks: deref raw pointers, call unsafe fns, FFI `extern` — invariants become your job.
- Associated types/constants, operator overloading via traits, supertraits.
- Type aliases, never type `!`, dynamically sized types, `fn` pointers vs closures.

## Exercises (this topic's code)
- `advanced.rs` — run: `rustc --edition 2021 practice/ch19-advanced/advanced.rs -o /tmp/p && /tmp/p`

- `macros.rs` — run: `rustc --edition 2021 practice/ch19-advanced/macros.rs -o /tmp/p && /tmp/p`

- `type_alias.rs` — run: `rustc --edition 2021 practice/ch19-advanced/type_alias.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Prefer safe abstraction; reach for `unsafe` only at the boundary (FFI/raw perf) and document invariants.
- Raw pointers can be created safely; dereferencing them is the unsafe part.
