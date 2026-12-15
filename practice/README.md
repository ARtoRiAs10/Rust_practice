# Practice — topic by topic, following The Rust Book

This folder is the reason the repo is called **Rust_practice**: every chapter
of [The Rust Book](https://doc.rust-lang.org/book/) (public, free,
doc.rust-lang.org/book) gets its own subfolder with learning material +
runnable code for that topic. Read the chapter, skim the folder README
(key concepts + pitfalls), run the exercise file, then break it on purpose.

## How to run any topic's code
```bash
rustc --edition 2021 practice/ch04-ownership/ownership.rs -o /tmp/p && /tmp/p
# ch11 (tests): rustc --test practice/ch11-testing/testing.rs -o /tmp/p && /tmp/p
# ch20 (server): run it, then in another terminal: curl 127.0.0.1:7878/
./scripts/check_practice.sh   # compiles + runs every topic (CI does this too)
```

## Chapter index (Book → practice folder → code)
| Book chapter | Folder | Topic code |
|---|---|---|
| 1 Getting Started | `ch01-getting-started/` | `debugging.rs`, `hello_world.rs` |
| 2 Guessing Game | `ch02-guessing-game/` | `guessing_game.rs`, `parse_input.rs` |
| 3 Common Concepts | `ch03-common-concepts/` | `comments.rs`, `control_flow.rs`, `data_types.rs`, `functions.rs`, `variables.rs` |
| 4 Ownership | `ch04-ownership/` | `ownership.rs`, `references.rs`, `slice.rs` |
| 5 Structs | `ch05-structs/` | `struct_update_intro.rs`, `structs.rs` |
| 6 Enums | `ch06-enums/` | `enums.rs`, `if_let.rs` |
| 7 Packages/Modules | `ch07-packages/` | `modules.rs`, `restaurant.rs` |
| 8 Collections | `ch08-collections/` | `collections.rs`, `strings_and_indexing.rs` |
| 9 Error Handling | `ch09-error-handling/` | `error_handling.rs`, `panic_and_expect.rs` |
| 10 Generics/Traits/Lifetimes | `ch10-generics/` | `generics.rs`, `lifetimes.rs`, `trait_bounds.rs`, `traits.rs` |
| 11 Testing | `ch11-testing/` | `assert_macros.rs`, `testing.rs` |
| 12 I/O Project (minigrep) | `ch12-io-project/` | `config_from_args.rs`, `minigrep.rs` |
| 13 Functional Features | `ch13-functional/` | `closures.rs`, `iterator_adapters.rs`, `iterators.rs` |
| 14 Cargo | `ch14-cargo/` | `profiles.rs`, `release_profiles.rs` |
| 15 Smart Pointers | `ch15-smart-pointers/` | `deref_coercion.rs`, `refcell_messenger.rs`, `smart_pointers.rs` |
| 16 Concurrency | `ch16-concurrency/` | `concurrency.rs`, `multi_producer.rs`, `scoped_threads.rs` |
| 17 OOP | `ch17-oop/` | `oop.rs`, `state_pattern_enum.rs` |
| 18 Patterns | `ch18-patterns/` | `match_guards.rs`, `patterns.rs` |
| 19 Advanced Features | `ch19-advanced/` | `advanced.rs`, `macros.rs`, `type_alias.rs` |
| 20 Web Server | `ch20-web-server/` | `http_parsing.rs`, `web_server.rs` |
| Appendices A–G | (reference) | book appendices (keywords, operators, prelude, editions…) — skim alongside chapters; no separate code, they are reference tables |

Notes: exercises are single-file, std-only, deterministic programs — the book's
external crates (`rand` in ch.2) are replaced with std equivalents so every
file compiles with bare `rustc`. The production-grade toolkit at the repo
root (`src/lib.rs` + `src/main.rs` + `cargo test`) is where chapters 7–13
come together in a real Cargo project.
