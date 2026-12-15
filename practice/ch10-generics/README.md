# Chapter 10: Generic Types, Traits, and Lifetimes — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Generic Data Types](https://doc.rust-lang.org/book/ch10-generics-ch10-01-generics.html)
- [Traits](https://doc.rust-lang.org/book/ch10-generics-ch10-02-traits.html)
- [Lifetimes](https://doc.rust-lang.org/book/ch10-generics-ch10-03-lifetime-syntax.html)

## Key concepts
- Generics `<T>` monomorphise — zero-cost abstraction; trait bounds `T: Trait` / `impl Trait` / `dyn Trait`.
- Traits define shared behaviour; blanket implementations; orphan rule basics.
- Lifetimes `'a` tie borrowed references' scopes; elision rules cover most signatures.

## Exercises (this topic's code)
- `generics.rs` — run: `rustc --edition 2021 practice/ch10-generics/generics.rs -o /tmp/p && /tmp/p`
- `traits.rs` — run: `rustc --edition 2021 practice/ch10-generics/traits.rs -o /tmp/p && /tmp/p`
- `lifetimes.rs` — run: `rustc --edition 2021 practice/ch10-generics/lifetimes.rs -o /tmp/p && /tmp/p`

- `trait_bounds.rs` — run: `rustc --edition 2021 practice/ch10-generics/trait_bounds.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Generics in signatures != runtime polymorphism: `dyn Trait` is the dynamic (vtable) choice.
- Lifetime annotations describe relationships for the checker; they don't extend any actual lifetime.
