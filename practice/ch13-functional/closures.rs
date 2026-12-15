use std::collections::HashMap;
struct Cacher<F: Fn(u32) -> u32> { calc: F, cache: HashMap<u32, u32> }
impl<F: Fn(u32) -> u32> Cacher<F> {
    fn new(calc: F) -> Self { Self { calc, cache: HashMap::new() } }
    fn value(&mut self, arg: u32) -> u32 { *self.cache.entry(arg).or_insert_with(|| (self.calc)(arg)) }
}
fn main() {
    let mut c = Cacher::new(|x| x * x);
    println!("square(5)={} square(5) cached={} square(6)={}", c.value(5), c.value(5), c.value(6));
    let mut calls = 0;
    let mut inc = || { calls += 1; calls }; // FnMut capture
    println!("inc={} inc={}", inc(), inc());
}
