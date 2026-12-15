#[derive(Debug)]
enum Coin { Penny, Nickel, Dime, Quarter(u8) }
fn value_in_cents(c: &Coin) -> u8 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(_state) => 25,
    }
}
fn plus_one(x: Option<i32>) -> Option<i32> { x.map(|v| v + 1) }
fn main() {
    let coins = [Coin::Penny, Coin::Quarter(2)];
    let total: u8 = coins.iter().map(value_in_cents).sum();
    println!("coins={coins:?} total_cents={total}");
    println!("plus_one(Some(5))={:?} plus_one(None)={:?}", plus_one(Some(5)), plus_one(None));
    if let Coin::Quarter(s) = coins[1] { println!("quarter from state {s}"); }
}
