# Chapter 12: An I/O Project — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Minigrep](https://doc.rust-lang.org/book/ch12-io-project-ch12-00-an-io-project.html)
- [Accepting args](https://doc.rust-lang.org/book/ch12-io-project-ch12-01-accepting-command-line-arguments.html)
- [Refactoring](https://doc.rust-lang.org/book/ch12-io-project-ch12-02-reading-a-file.html)
- [TDD](https://doc.rust-lang.org/book/ch12-io-project-ch12-03-refactoring-to-improve-testability.html)
- [Env vars](https://doc.rust-lang.org/book/ch12-io-project-ch12-04-environment-variables.html)
- [Stderr](https://doc.rust-lang.org/book/ch12-io-project-ch12-05-working-with-environment-variables.html)

## Key concepts
- Structure a binary: `main.rs` thin, `run()` returning `Result`, config struct from args.
- Search as a pure function (`search(query, contents) -> Vec<&str>`) = testable without I/O.
- `CASE_INSENSITIVE=1` env toggle (book ch.12); errors to stderr, exit nonzero.

## Exercises (this topic's code)
- `minigrep.rs` — run: `rustc --edition 2021 practice/ch12-io-project/minigrep.rs -o /tmp/p && /tmp/p`

- `config_from_args.rs` — run: `rustc --edition 2021 practice/ch12-io-project/config_from_args.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- The book's final minigrep reads a real file; this single-file version falls back to a built-in corpus so `rustc ... && ./minigrep` works anywhere.
- Pure `search` + thin `main` is the same layering as this repo's lib/CLI split.
