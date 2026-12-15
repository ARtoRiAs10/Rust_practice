# Chapter 20: Final Project — Building a Web Server — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Single-threaded server](https://doc.rust-lang.org/book/ch20-web-server-ch20-01-single-threaded.html)
- [Single-threaded, graceful](https://doc.rust-lang.org/book/ch20-web-server-ch20-02-stateful-servers.html)
- [Thread pool](https://doc.rust-lang.org/book/ch20-web-server-ch20-03-graceful-shutdown-and-cleanup.html)

## Key concepts
- `TcpListener` accept loop, parse request line, respond with `HTTP/1.1` status + body.
- Routing by path (`/` 200, everything else 404 here); book extends to `ThreadPool` + graceful shutdown (ch.20-03) and a multithreaded server.
- This practice version handles ONE request then exits so it is scriptable: `curl localhost:7878/` while it runs.

## Exercises (this topic's code)
- `web_server.rs` — run: `rustc --edition 2021 practice/ch20-web-server/web_server.rs -o /tmp/p && /tmp/p`

- `http_parsing.rs` — run: `rustc --edition 2021 practice/ch20-web-server/http_parsing.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- HTTP is text: you are writing bytes on a socket — no framework magic.
- A blocking single-threaded server stalls on `/sleep` (book's lesson) — thread pools fix it; don't ship this toy unchanged.
