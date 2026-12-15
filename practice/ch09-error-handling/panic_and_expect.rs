// Book 9.1: panic!, unwrap, expect.
// This demo is SAFE by default: it only panics when you pass --panic-demo.
fn main() {
    println!("unwrap/expect panic on None/Err with a clear message; panic! unwinds and exits 101.");
    if std::env::args().any(|a| a == "--panic-demo") {
        let v: Option<i32> = None;
        v.expect("value required for demo"); // intentionally panics if you pass the flag
    }
    println!("(no flag given: survived. try: ./panic_and_expect --panic-demo)");
}
