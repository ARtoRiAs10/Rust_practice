// Book 19.6 (appendix-adjacent): macro_rules! — declarative macros you can write yourself.
macro_rules! say_hello {
    () => { println!("hello from a macro") };
    ($name:expr) => { println!("hello, {}!", $name) };
}
macro_rules! my_vec {
    ($($x:expr),* $(,)?) => {{ let mut v = Vec::new(); $(v.push($x);)* v }};
}
fn main() {
    say_hello!();
    say_hello!("macro_rules");
    let v = my_vec![1, 2, 3,];
    println!("my_vec! = {v:?} (compare std vec!)");
}
