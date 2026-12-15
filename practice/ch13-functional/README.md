# Chapter 13: Functional Language Features — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Closures](https://doc.rust-lang.org/book/ch13-functional-ch13-01-closures.html)
- [Iterators](https://doc.rust-lang.org/book/ch13-functional-ch13-02-iterators.html)
- [Improving I/O](https://doc.rust-lang.org/book/ch13-functional-ch13-03-improving-our-io-project.html)
- [Performance](https://doc.rust-lang.org/book/ch13-functional-ch13-04-performance.html)

## Key concepts
- Closures capture env (`Fn`/`FnMut`/`FnOnce`); Cacher memoisation pattern with HashMap.
- Iterators are lazy: `map/filter/zip/fold` compose; `collect` drives evaluation.
- Iterator chains replace loops without the book's measured penalty (zero-cost).

## Exercises (this topic's code)
- `closures.rs` — run: `rustc --edition 2021 practice/ch13-functional/closures.rs -o /tmp/p && /tmp/p`
- `iterators.rs` — run: `rustc --edition 2021 practice/ch13-functional/iterators.rs -o /tmp/p && /tmp/p`

- `iterator_adapters.rs` — run: `rustc --edition 2021 practice/ch13-functional/iterator_adapters.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- A closure that mutates captured state is `FnMut` — the compiler infers it.
- Laziness surprise: nothing runs until consumed (`sum`, `collect`, `for`).
