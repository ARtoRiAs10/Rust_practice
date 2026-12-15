#[derive(Debug, Clone)]
struct Rectangle { width: u32, height: u32 }
impl Rectangle {
    fn new(w: u32, h: u32) -> Self { Self { width: w, height: h } }
    fn area(&self) -> u32 { self.width * self.height }
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
struct Color(u8, u8, u8); // tuple struct newtype
fn main() {
    let r = Rectangle::new(30, 50);
    let small = Rectangle { height: 10, ..r.clone() };
    println!("rect={r:?} area={} can_hold_small={}", r.area(), r.can_hold(&small));
    let red = Color(255, 0, 0);
    println!("red=({}, {}, {})", red.0, red.1, red.2);
}
