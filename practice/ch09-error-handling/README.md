# Chapter 9: Error Handling — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Panic!](https://doc.rust-lang.org/book/ch09-error-handling-ch09-01-unwind.html)
- [Recoverable Errors](https://doc.rust-lang.org/book/ch09-error-handling-ch09-02-recoverable-errors-with-result.html)

## Key concepts
- `panic!` = unrecoverable bug path (unwinds, drops, exits nonzero).
- `Result<T,E>` + `?` propagates; `unwrap`/`expect` only when failure is truly impossible (or in toys/tests).
- Custom error enums beat stringly-typed errors; `Box<dyn Error>` for quick binaries.

## Exercises (this topic's code)
- `error_handling.rs` — run: `rustc --edition 2021 practice/ch09-error-handling/error_handling.rs -o /tmp/p && /tmp/p`

- `panic_and_expect.rs` — run: `rustc --edition 2021 practice/ch09-error-handling/panic_and_expect.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- `unwrap` in library code turns callers' recoverable errors into crashes.
- The toolkit CLI models this: exit code 2 + stderr message, no panics on missing files (see src/main.rs tests).
