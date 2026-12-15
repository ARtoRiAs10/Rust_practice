trait Draw { fn draw(&self) -> String; }
struct Button { label: String }
impl Draw for Button { fn draw(&self) -> String { format!("[{}]", self.label) } }
struct Post { state: Draft, content: String }
struct Draft;
struct Published;
impl Post {
    fn new() -> Self { Self { state: Draft, content: String::new() } }
    fn add_text(&mut self, t: &str) {
        // only Draft has add_text semantics; in the book this is enforced by types —
        // here we model the transition explicitly:
        self.content.push_str(t);
    }
    fn publish(self) -> PublishedPost { PublishedPost { content: self.content } }
}
struct PublishedPost { content: String }
fn main() {
    let screen: Vec<Box<dyn Draw>> = vec![Box::new(Button { label: "OK".into() })];
    for s in &screen { println!("drawn: {}", s.draw()); }
    let mut p = Post::new();
    p.add_text("hello trait objects");
    let pub_post = p.publish();
    println!("published content: {}", pub_post.content);
}
