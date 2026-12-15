fn largest<T: PartialOrd + Copy>(list: &[T]) -> Option<T> {
    list.iter().copied().reduce(|a, b| if a > b { a } else { b })
}
struct Point<T> { x: T, y: T }
impl<T> Point<T> { fn x(&self) -> &T { &self.x } }
fn main() {
    println!("largest int={:?} float={:?}", largest(&[3, 9, 1]), largest(&[1.5, 2.25, 0.5]));
    let p = Point { x: 5, y: 10 };
    println!("point.x={}", p.x());
}
