# Chapter 17: Object Oriented Programming Features — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [OOP basics](https://doc.rust-lang.org/book/ch17-oop-ch17-01-what-is-oo.html)
- [Trait objects](https://doc.rust-lang.org/book/ch17-oop-ch17-02-trait-objects.html)
- [State pattern](https://doc.rust-lang.org/book/ch17-oop-ch17-03-oo-design-patterns.html)

## Key concepts
- Rust has no classes: behaviour via traits; state via type-state (encode states in the type system).
- Trait objects `Box<dyn Trait>`: runtime polymorphism chosen per-value.
- Book's blog Post/Draft/Published example as a state machine.

## Exercises (this topic's code)
- `oop.rs` — run: `rustc --edition 2021 practice/ch17-oop/oop.rs -o /tmp/p && /tmp/p`

- `state_pattern_enum.rs` — run: `rustc --edition 2021 practice/ch17-oop/state_pattern_enum.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Type-state makes invalid transitions unrepresentable — stronger than runtime checks.
- `dyn` dispatches through a vtable; generics (ch10) dispatch at compile time.
