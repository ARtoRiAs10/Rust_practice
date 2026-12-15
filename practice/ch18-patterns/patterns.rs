fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        1..=9 => "small",
        _ => "big",
    }
}
fn main() {
    let some = Some(7);
    if let Some(v) = some { println!("if let: {v}"); }
    let Some(v) = some else { unreachable!("irrefutable after match above") };
    let mut v2 = vec!['a', 'b'];
    while let Some(c) = v2.pop() { print!("{c} "); }
    println!();
    for n in [-5, 0, 3, 42] { println!("{n} -> {}", classify(n)); }
    let point = (3, 4);
    // @ bindings in a refutable position need match/if let, not a bare let:
    if let (x @ 0..=5, y) = point { println!("bindings: x={x} y={y}"); }
}
