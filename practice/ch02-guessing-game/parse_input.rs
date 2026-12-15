// Book ch.2 sections 2-4: reading input and handling parse failures with match.
use std::io::{self, BufRead};
fn main() {
    println!("type a number (anything else is handled, not a crash):");
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let t = line.trim();
        match t.parse::<i64>() {
            Ok(n) if n < 0 => println!("{n}: negative"),
            Ok(n) => println!("{n}: non-negative"),
            Err(_) => println!("{t:?}: not a number — book uses match + continue here"),
        }
        break; // one line is enough for the demo
    }
}
