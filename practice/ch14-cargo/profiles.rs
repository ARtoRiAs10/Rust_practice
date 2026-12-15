fn main() {
    println!("debug_assertions={} (compile with -O / --release profile to flip it)",
        cfg!(debug_assertions));
    println!("try: rustc -O profiles.rs -o /tmp/p && /tmp/p  # opt-level 2, assertions off");
}
