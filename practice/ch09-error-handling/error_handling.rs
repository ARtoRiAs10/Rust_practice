use std::fs;
#[derive(Debug)]
enum ReadError { NotFound(String), Empty(String) }
fn first_line(path: &str) -> Result<String, ReadError> {
    let content = fs::read_to_string(path).map_err(|_| ReadError::NotFound(path.into()))?;
    content.lines().next().map(|s| s.to_string()).ok_or_else(|| ReadError::Empty(path.into()))
}
fn parse_positive(s: &str) -> Result<u32, String> {
    s.trim().parse().map_err(|_| format!("not a number: {s}")) // ?-style propagation via map_err chain below
}
fn main() {
    println!("missing file -> {:?}", first_line("/tmp/definitely-not-here-rl.txt"));
    std::fs::write("/tmp/rl-demo.txt", "hello errors
second line
").unwrap();
    println!("first line -> {:?}", first_line("/tmp/rl-demo.txt"));
    println!("parse_positive -> {:?}", parse_positive(" 42 ").map_err(|e| e));
    let _ = parse_positive("x").map_err(|e| println!("parse error (handled): {e}"));
}
