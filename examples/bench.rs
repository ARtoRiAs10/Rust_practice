//! Benchmark: naive linear-search frequencies vs HashMap production path.
//! Run: cargo run --release --example bench
//!
//! Corpus scales vocabulary so the quadratic-vs-hash gap is visible at the
//! largest size without making the naive baseline take minutes (the original
//! 50k-distinct x 200k-token x 20-iter design was effectively unbounded).
use std::time::{Duration, Instant};

fn corpus(tokens: usize, distinct: usize) -> String {
    let mut s = String::with_capacity(tokens * 8);
    for i in 0..tokens {
        s.push_str(&format!("word{} ", i % distinct));
    }
    s
}

fn time<F: FnMut()>(iters: u32, mut f: F) -> Duration {
    let t0 = Instant::now();
    for _ in 0..iters {
        f();
    }
    t0.elapsed()
}

fn main() {
    println!("tokens distinct | naive/iter | hashmap/iter | speedup");
    for (tokens, distinct, naive_iters) in [
        (10_000usize, 100usize, 20u32),
        (50_000, 1_000, 5),
        (100_000, 5_000, 3),
    ] {
        let text = corpus(tokens, distinct);
        let naive = time(naive_iters, || {
            std::hint::black_box(rust_practice::frequencies_naive(&text));
        });
        let prod_iters = 20;
        let prod = time(prod_iters, || {
            std::hint::black_box(rust_practice::frequencies(&text));
        });
        let naive_per = naive.as_secs_f64() / naive_iters as f64;
        let prod_per = prod.as_secs_f64() / prod_iters as f64;
        println!(
            "{tokens} {distinct} | {naive_per:.4}s | {prod_per:.4}s | {:.1}x",
            naive_per / prod_per
        );
    }
}
