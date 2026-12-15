// Book 15.5 worked example: interior mutability with RefCell + a mock in tests.
use std::cell::RefCell;
trait Messenger { fn send(&self, msg: &str); }
struct LimitMessenger { sent: RefCell<Vec<String>> }
impl LimitMessenger {
    fn new() -> Self { Self { sent: RefCell::new(vec![]) } }
    fn messages(&self) -> Vec<String> { self.sent.borrow().clone() }
}
impl Messenger for LimitMessenger {
    fn send(&self, msg: &str) { self.sent.borrow_mut().push(msg.to_string()); }
}
fn main() {
    let m = LimitMessenger::new();
    m.send("hello interior mutability"); // &self but mutates via RefCell
    println!("sent={:?}", m.messages());
}
