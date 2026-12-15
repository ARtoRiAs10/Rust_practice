// Book 10.2 companion: trait bounds in two syntaxes + blanket behaviour.
use std::fmt::Display;
fn longest_display<T: Display>(items: &[T]) -> String {
    items.iter().map(|i| i.to_string()).max_by_key(|s| s.len()).unwrap_or_default()
}
trait Summarize { fn summary(&self) -> String; }
impl<T: Display> Summarize for Vec<T> {
    fn summary(&self) -> String { format!("vec with {} items", self.len()) }
}
fn main() {
    println!("longest={}", longest_display(&["a", "longest one", "mid"]));
    println!("blanket impl: {}", vec![1, 2, 3].summary());
}
