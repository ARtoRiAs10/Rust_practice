// Book 17.3 state pattern the ENUM way — contrast with type-state in oop.rs.
// The enum version allows calling publish() twice-style misuse at runtime types;
// the type-state version makes Draft.content inaccessible after publish. Both are in this chapter's folder.
#[derive(Debug)]
enum State { Draft, Published }
struct Post { state: State, content: String }
impl Post {
    fn new() -> Self { Self { state: State::Draft, content: String::new() } }
    fn add_text(&mut self, t: &str) { self.content.push_str(t); }
    fn publish(&mut self) { self.state = State::Published; }
    fn content(&self) -> &str {
        if matches!(self.state, State::Published) { &self.content } else { "" }
    }
}
fn main() {
    let mut p = Post::new();
    p.add_text("enum-state post");
    println!("before publish content={:?} (hidden by runtime check)", p.content());
    p.publish();
    println!("after publish content={:?}", p.content());
}
