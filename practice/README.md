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
| 1 Getting Started | `ch01-getting-started/` | `hello_world.rs` |
| 2 Guessing Game | `ch02-guessing-game/` | `guessing_game.rs` |
| 3 Common Concepts | `ch03-common-concepts/` | `variables.rs`, `data_types.rs`, `control_flow.rs` |
| 4 Ownership | `ch04-ownership/` | `ownership.rs`, `slice.rs` |
| 5 Structs | `ch05-structs/` | `structs.rs` |
| 6 Enums | `ch06-enums/` | `enums.rs` |
| 7 Packages/Modules | `ch07-packages/` | `modules.rs` |
| 8 Collections | `ch08-collections/` | `collections.rs` |
| 9 Error Handling | `ch09-error-handling/` | `error_handling.rs` |
| 10 Generics/Traits/Lifetimes | `ch10-generics/` | `generics.rs`, `traits.rs`, `lifetimes.rs` |
| 11 Testing | `ch11-testing/` | `testing.rs` (`rustc --test`) |
| 12 I/O Project (minigrep) | `ch12-io-project/` | `minigrep.rs` |
| 13 Functional Features | `ch13-functional/` | `closures.rs`, `iterators.rs` |
| 14 Cargo | `ch14-cargo/` | `profiles.rs` |
| 15 Smart Pointers | `ch15-smart-pointers/` | `smart_pointers.rs` |
| 16 Concurrency | `ch16-concurrency/` | `concurrency.rs` |
| 17 OOP | `ch17-oop/` | `oop.rs` |
| 18 Patterns | `ch18-patterns/` | `patterns.rs` |
| 19 Advanced Features | `ch19-advanced/` | `advanced.rs` |
| 20 Web Server | `ch20-web-server/` | `web_server.rs` |
| Appendices A–G | (reference) | book appendices (keywords, operators, prelude, editions…) — skim alongside chapters; no separate code, they are reference tables |

Notes: exercises are single-file, std-only, deterministic programs — the book's
external crates (`rand` in ch.2) are replaced with std equivalents so every
file compiles with bare `rustc`. The production-grade toolkit at the repo
root (`src/lib.rs` + `src/main.rs` + `cargo test`) is where chapters 7–13
come together in a real Cargo project.
