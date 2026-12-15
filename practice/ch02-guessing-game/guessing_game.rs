use std::cmp::Ordering;
use std::io::{self, BufRead};

fn feedback(guess: u32, secret: u32) -> Ordering {
    guess.cmp(&secret)
}

fn main() {
    let secret = 42u32; // fixed (book uses rand crate) = deterministic, scriptable practice
    let stdin = io::stdin();
    println!("Guess the number (1-100). Try piping guesses: echo -e '50\n42' | ./guessing_game");
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Ok(guess) = line.trim().parse::<u32>() else {
            println!("Please type a number.");
            continue;
        };
        match feedback(guess, secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                return;
            }
        }
    }
    println!("(input ended — secret was {secret})");
}
