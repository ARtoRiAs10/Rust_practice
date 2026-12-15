# Chapter 11: Writing Automated Tests — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [How to Write Tests](https://doc.rust-lang.org/book/ch11-testing-ch11-01-writing-tests.html)
- [Running Tests](https://doc.rust-lang.org/book/ch11-testing-ch11-02-running-tests.html)
- [Test Organisation](https://doc.rust-lang.org/book/ch11-testing-ch11-03-test-organization.html)

## Key concepts
- `#[test]` fns under `#[cfg(test)]`; `cargo test` harness; assertion messages.
- `#[should_panic]`, `Result`-returning tests, integration tests in `tests/` (this repo uses both: `tests/` dir + BDD).
- Run this file's tests with `rustc --test ... && ./p` (check_practice.sh does this automatically).

## Exercises (this topic's code)
- `testing.rs` — run: `rustc --edition 2021 practice/ch11-testing/testing.rs -o /tmp/p && /tmp/p`

- `assert_macros.rs` — run: `rustc --edition 2021 practice/ch11-testing/assert_macros.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Tests that need files/network must be hermetic — seed/freeze, inject (see tests/bdd.rs).
- Doc-tests (`///` examples) double as documentation; broken examples fail CI.
