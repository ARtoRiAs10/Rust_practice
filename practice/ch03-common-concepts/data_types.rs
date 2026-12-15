fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (a, b, c) = tup;
    let arr = [1, 2, 3, 4, 5];
    let sum: i32 = arr.iter().sum();
    println!("tup=({a}, {b}, {c}) arr_sum={sum} first={}", arr[0]);
    // goroutine-free arithmetic demo: parse with type annotation
    let guess: u32 = "42".parse().expect("not a number");
    println!("guess={guess}");
}
