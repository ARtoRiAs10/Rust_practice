use std::io::{Read, Write};
use std::net::TcpListener;

/// Handles exactly one request (practice-friendly): run it, curl it, it exits.
fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("bind 7878");
    println!("listening on http://127.0.0.1:7878 (one request, then exit) — try: curl 127.0.0.1:7878/");
    let (mut stream, _addr) = listener.accept().expect("accept");
    let mut buf = [0u8; 1024];
    let _ = stream.read(&mut buf);
    let req = String::from_utf8_lossy(&buf);
    let first = req.lines().next().unwrap_or("");
    let (status, body) = if first.starts_with("GET / ") || first == "GET / HTTP/1.1" {
        ("200 OK", "Hello from Rust Book ch.20 practice server!")
    } else {
        ("404 NOT FOUND", "not found")
    };
    let response = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
    println!("served: {first} -> {status}");
}
