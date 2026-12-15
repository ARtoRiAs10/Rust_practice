use std::collections::HashMap;
fn main() {
    let mut v = vec![1, 2, 3];
    v.push(4);
    println!("vec={v:?} second={:?}", v.get(1));
    let mut s = String::from("hello");
    s.push_str(" rust");
    println!("string={s} chars={}", s.chars().count());
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for w in "the fox the dog the".split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by_key(|(_, c)| std::cmp::Reverse(**c));
    println!("counts_sorted={sorted:?}");
}
