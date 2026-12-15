use std::ops::Add;
#[derive(Debug, PartialEq)]
struct Millimeters(u32);
impl Add for Millimeters {
    type Output = Self;
    fn add(self, other: Self) -> Self { Millimeters(self.0 + other.0) }
}
fn print_longer<'a>(a: &'a str, b: &'a str) -> &'a str { if a.len() > b.len() { a } else { b } }
fn main() {
    let total = Millimeters(5) + Millimeters(7);
    println!("Millimeters add: {total:?}");
    let mut num = 42;
    let ptr = &mut num as *mut i32;
    unsafe { *ptr += 1; } // invariant: ptr is valid, aligned, unique — our responsibility
    println!("after unsafe raw-pointer bump: num={num}");
    println!("longer={}", print_longer("rust", "borrow checker"));
    let _never: fn() -> ! = || panic!("diverges");
}
