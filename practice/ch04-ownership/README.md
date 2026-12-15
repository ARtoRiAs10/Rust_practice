# Chapter 4: Understanding Ownership — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [What is Ownership?](https://doc.rust-lang.org/book/ch04-ownership-ch04-01-what-is-ownership.html)
- [References and Borrowing](https://doc.rust-lang.org/book/ch04-ownership-ch04-02-references-and-borrowing.html)
- [The Slice Type](https://doc.rust-lang.org/book/ch04-ownership-ch04-03-slices.html)

## Key concepts
- Each value has one owner; assignment moves; `drop` at scope end. `Copy` types (ints, bool) copy instead.
- Borrowing `&T` / `&mut T`: many shared XOR one mutable; no dangling refs (borrow checker).
- Slices `&str`, `&[T]` borrow without owning — first_word-style APIs take slices, not `String`.

## Exercises (this topic's code)
- `ownership.rs` — run: `rustc --edition 2021 practice/ch04-ownership/ownership.rs -o /tmp/p && /tmp/p`
- `slice.rs` — run: `rustc --edition 2021 practice/ch04-ownership/slice.rs -o /tmp/p && /tmp/p`

- `references.rs` — run: `rustc --edition 2021 practice/ch04-ownership/references.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- `String` moves on assignment; use `.clone()` deliberately, not by reflex.
- The borrow checker fights at compile time so runtime stays GC-free.
