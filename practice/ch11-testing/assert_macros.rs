// Book 11.1: assert!, assert_eq!, assert_ne! — also usable outside #[test] (they panic on failure).
fn greeting(name: &str) -> String { format!("Hello, {name}!") }
fn main() {
    assert!(greeting("world") == "Hello, world!");
    assert_eq!(greeting("Rust"), "Hello, Rust!");
    assert_ne!(greeting("x"), greeting("y"));
    println!("all assertions passed — assert macros panic with file/line info on failure");
}
