use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;
fn main() {
    let handle = thread::spawn(|| { thread::sleep(Duration::from_millis(10)); 42 });
    println!("joined thread value={}", handle.join().unwrap());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { let _ = tx.send("msg from thread"); });
    println!("channel: {}", rx.recv().unwrap());
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..4 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || { *c.lock().unwrap() += 1; }));
    }
    for h in handles { h.join().unwrap(); }
    println!("Arc<Mutex> counter={} (4 threads x +1)", counter.lock().unwrap());
}
