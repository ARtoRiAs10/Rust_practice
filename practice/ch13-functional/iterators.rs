fn main() {
    let v = vec![1, 2, 3, 4, 5];
    let sum: i32 = v.iter().map(|x| x * 2).filter(|x| *x > 4).sum();
    let pairs: Vec<(&str, i32)> = ["a", "b"].iter().zip(&v).map(|(s, n)| (*s, *n)).collect();
    let folded = v.iter().fold(0, |acc, x| acc + x);
    println!("map/filter sum={sum} zip={pairs:?} fold={folded}");
}
