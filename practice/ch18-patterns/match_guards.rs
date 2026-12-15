// Book 18.3: match guards and wildcard patterns.
fn main() {
    let pair = (2, -2);
    match pair {
        (x, y) if x == y => println!("equal: {pair:?}"),
        (x, y) if x + y == 0 => println!("opposites: {pair:?}"),
        _ => println!("other: {pair:?}"),
    }
    let msg = Some(0u8);
    match msg {
        Some(0) => println!("zero"),
        Some(n) => println!("non-zero: {n}"),
        None => println!("none"),
    }
}
