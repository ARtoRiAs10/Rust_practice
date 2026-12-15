# Chapter 5: Using Structs to Structure Related Data — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Defining/Instantiating](https://doc.rust-lang.org/book/ch05-structs-ch05-01-defining-structs.html)
- [A Rectangle Program](https://doc.rust-lang.org/book/ch05-structs-ch05-02-example-structs.html)
- [Method Syntax](https://doc.rust-lang.org/book/ch05-structs-ch05-03-method-syntax.html)

## Key concepts
- Named-field structs, tuple structs (newtypes), unit structs; `#[derive(Debug)]` for `{:?}`.
- `impl` blocks: methods (`&self`) + associated functions (`::new`).
- Struct update syntax `..other` moves remaining fields.

## Exercises (this topic's code)
- `structs.rs` — run: `rustc --edition 2021 practice/ch05-structs/structs.rs -o /tmp/p && /tmp/p`

- `struct_update_intro.rs` — run: `rustc --edition 2021 practice/ch05-structs/struct_update_intro.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Methods take `self`/`&self`/`&mut self` — receiver choice is an ownership decision.
- Ownership again: moving a field out of a borrowed struct is rejected.
