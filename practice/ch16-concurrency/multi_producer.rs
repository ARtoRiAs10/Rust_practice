// Book 16.2: multiple producers — clone the sender per thread (mpsc = multi-producer).
use std::sync::mpsc;
use std::thread;
fn main() {
    let (tx, rx) = mpsc::channel::<String>();
    for i in 0..3 {
        let t = tx.clone();
        thread::spawn(move || {
            let _ = t.send(format!("producer {i}"));
        });
    }
    drop(tx); // close the channel so rx terminates after all clones drop
    let mut got: Vec<String> = rx.iter().collect();
    got.sort();
    println!("received {}: {got:?}", got.len());
}
