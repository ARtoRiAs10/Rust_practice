// Book 4.2: references and borrowing rules.
// Many immutable borrows XOR one mutable borrow — enforced at compile time.
fn main() {
    let mut s = String::from("borrow checker");
    let a = &s;
    let b = &s; // two immutable borrows: fine
    println!("{a} / {b} (len {})", s.len());
    let m = &mut s; // mutable borrow after the shared ones end (NLL)
    m.push_str(" says no");
    println!("now mutable: {m}");
    // Uncommenting `let dangling = &s;` after s is moved etc. is rejected by rustc —
    // try it yourself; that compile error IS the lesson of ch.4.
}
