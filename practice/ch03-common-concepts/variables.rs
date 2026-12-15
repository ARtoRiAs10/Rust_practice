fn main() {
    let x = 5; // immutable
    let x = x + 1; // shadowing: new variable, old one gone
    let mut spaces = "   ";
    spaces = spaces.trim();
    println!("x={x} spaces_len={}", spaces.len());
    const MAX_POINTS: u32 = 100_000;
    println!("MAX_POINTS={MAX_POINTS}");
}
