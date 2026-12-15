trait Summary { fn summarize(&self) -> String; }
struct Tweet { username: String, content: String, retweets: u64 }
impl Summary for Tweet {
    fn summarize(&self) -> String { format!("{}: {}", self.username, self.content) }
}
fn notify(item: &impl Summary) { println!("breaking: {}", item.summarize()); }
fn main() {
    let t = Tweet { username: "rust".into(), content: "generics are zero-cost".into(), retweets: 3 };
    notify(&t);
    let items: Vec<Box<dyn Summary>> = vec![Box::new(t)];
    for i in &items { println!("dyn: {}", i.summarize()); }
}
