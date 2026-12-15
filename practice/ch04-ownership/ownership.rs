fn take_ownership(s: String) { println!("owned: {s}"); }
fn copy_number(n: i32) { println!("copied: {n}"); }
fn main() {
    let s1 = String::from("hello");
    take_ownership(s1.clone()); // clone: s1 still valid
    take_ownership(s1); // move: s1 no longer usable below (comment out to see the error)
    let n = 5;
    copy_number(n);
    println!("n still usable (Copy): {n}");
    let mut s = String::from("borrow");
    let r = &s;
    println!("immutable borrow: {r}");
    s.push_str("-ed"); // allowed again: borrow ended (NLL)
    println!("mutated: {s}");
}
