// Book 16.1 (modern form): scoped threads borrow local data safely (stable since 1.63).
fn main() {
    let numbers = vec![1, 2, 3, 4];
    let mut sum = 0;
    std::thread::scope(|scope| {
        let h = scope.spawn(|| numbers.iter().sum::<i32>());
        sum += h.join().unwrap();
    });
    println!("scoped thread borrowed &numbers, partial sum={sum}");
    // non-scoped spawn would require 'static/move ownership of `numbers`.
}
