use std::cell::RefCell;
use std::rc::Rc;
#[derive(Debug)]
enum List { Cons(i32, Box<List>), Nil }
struct Guard(&'static str);
impl Drop for Guard { fn drop(&mut self) { println!("dropping {}", self.0); } }
fn main() {
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("boxed list: {list:?}");
    let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
    let a = Rc::clone(&shared);
    a.borrow_mut().push(4);
    println!("Rc<RefCell> clone-count={} value={:?}", Rc::strong_count(&shared), shared.borrow());
    let g = Guard("guard");
    drop(g); // explicit early drop
    println!("after explicit drop");
}
