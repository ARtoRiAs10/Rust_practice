fn main() {
    let n = 7;
    let label = if n % 2 == 0 { "even" } else { "odd" };
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 3 { break counter * 10; }
    };
    let mut total = 0;
    for i in 1..=4 { total += i; } // 10
    while total > 10 { total -= 1; }
    println!("n={n} ({label}) loop={result} for_total={total}");
}
