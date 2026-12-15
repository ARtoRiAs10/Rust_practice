// Book 3.3: functions — typed signatures, statement vs expression, return values.
fn fib(n: u32) -> u32 {
    match n { 0 => 0, 1 => 1, k => fib(k - 1) + fib(k - 2) }
}
fn main() {
    let seq: Vec<u32> = (0..8).map(fib).collect();
    println!("fib(0..8) = {seq:?}");
    let five = adder(5); // last expression, no semicolon = return value
    println!("adder(5) = {five}");
}
fn adder(x: i32) -> i32 { x + 1 }
