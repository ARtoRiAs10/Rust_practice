# Chapter 2: Programming a Guessing Game — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Guessing Game](https://doc.rust-lang.org/book/ch02-guessing-game-ch02-00-introduction.html)

## Key concepts
- `let mut` + `sh-console`: input via `std::io::stdin().read_line`, parse with `parse::<u32>()`.
- `match` on `Ordering` from `cmp`; loop until correct.
- Book uses the `rand` crate; here the secret (42) is fixed so the exercise runs with zero dependencies and is scriptable: `echo 50 | .../guessing_game`.

## Exercises (this topic's code)
- `guessing_game.rs` — run: `rustc --edition 2021 practice/ch02-guessing-game/guessing_game.rs -o /tmp/p && /tmp/p`

- `parse_input.rs` — run: `rustc --edition 2021 practice/ch02-guessing-game/parse_input.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- `read_line` returns `Ok(0)` on EOF — handle it instead of looping forever.
- `expect()` is fine in a toy; production code propagates errors (see ch09 in this repo's toolkit CLI).
