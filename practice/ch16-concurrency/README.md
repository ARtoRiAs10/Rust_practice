# Chapter 16: Fearless Concurrency — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Threads](https://doc.rust-lang.org/book/ch16-concurrency-ch16-01-threads.html)
- [Message passing](https://doc.rust-lang.org/book/ch16-concurrency-ch16-02-message-passing.html)
- [Shared state](https://doc.rust-lang.org/book/ch16-concurrency-ch16-03-shared-state.html)
- [Sync traits](https://doc.rust-lang.org/book/ch16-concurrency-ch16-04-extensible-concurrency-sync-and-send.html)

## Key concepts
- `thread::spawn` + `join`; scoped threads (1.63+) borrow safely.
- MPSC channels: ownership moves with the message — no data races.
- `Arc<Mutex<T>>`: shared + synchronised; `Send`/`Sync` marker traits enforced by the compiler.

## Exercises (this topic's code)
- `concurrency.rs` — run: `rustc --edition 2021 practice/ch16-concurrency/concurrency.rs -o /tmp/p && /tmp/p`

- `scoped_threads.rs` — run: `rustc --edition 2021 practice/ch16-concurrency/scoped_threads.rs -o /tmp/p && /tmp/p`

- `multi_producer.rs` — run: `rustc --edition 2021 practice/ch16-concurrency/multi_producer.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- `move` closures into threads transfer ownership — the checker verifies thread-safety.
- Deadlock is still possible with Mutex (lock ordering) — fearless != magic.
