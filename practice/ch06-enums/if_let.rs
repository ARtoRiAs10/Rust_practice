// Book 6.3: if let — concise handling when only one variant matters.
#[derive(Debug)]
enum Coin { Penny, Nickel, Dime, Quarter(u8) }
fn main() {
    let coin = Coin::Quarter(7);
    match &coin {
        Coin::Quarter(state) => println!("State quarter from {state}"),
        _ => {}
    }
    if let Coin::Quarter(state) = coin {
        println!("if let: State quarter from {state}");
    } else {
        println!("if let else-branch (Quarter not matched)");
    }
}
