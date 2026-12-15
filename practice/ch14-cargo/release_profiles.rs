// Book 14.1: release profile knobs, demonstrated with cfg! (see profiles.rs for debug_assertions).
fn main() {
    println!("opt-level is a build-time choice: debug_assertions={} (overflow checks follow it)",
        cfg!(debug_assertions));
    println!("this repo's Cargo.toml: [profile.release] opt-level=3, lto=true, codegen-units=1");
    println!("cargo build --release is what BENCHMARKS.md measured");
}
