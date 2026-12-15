# Chapter 8: Common Collections — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Vectors](https://doc.rust-lang.org/book/ch08-collections-ch08-01-vectors.html)
- [Strings](https://doc.rust-lang.org/book/ch08-collections-ch08-02-strings.html)
- [Hash Maps](https://doc.rust-lang.org/book/ch08-collections-ch08-03-hash-maps.html)

## Key concepts
- `Vec<T>` heap sequence; `String` UTF-8 bytes (indexing forbidden — use chars/bytes/slices).
- `HashMap<K,V>`: insert/get/entry API; iteration order is unspecified (sort for deterministic output).
- Ownership moves into collections; borrowing while mutating is the classic fight.

## Exercises (this topic's code)
- `collections.rs` — run: `rustc --edition 2021 practice/ch08-collections/collections.rs -o /tmp/p && /tmp/p`

- `strings_and_indexing.rs` — run: `rustc --edition 2021 practice/ch08-collections/strings_and_indexing.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- This repo's toolkit `frequencies` is exactly this chapter's HashMap exercise, plus deterministic tie-breaking the book leaves open.
- `entry().or_insert(0)` is the idiomatic counting pattern (used in src/lib.rs).
