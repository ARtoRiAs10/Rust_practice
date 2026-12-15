// Book 1.2/1.3 companion: debugging with rustc/cargo.
// println! is the first debugger; {:?} (Debug) is how you inspect values.
#[derive(Debug)]
struct Config { port: u16, debug: bool }
fn main() {
    let cfg = Config { port: 7878, debug: true };
    println!("config={cfg:?}");               // Debug formatting
    println!("config pretty={cfg:#?}");        // pretty Debug
    assert_eq!(cfg.port, 7878);                // assertion (panics in debug if wrong)
    assert!(cfg.debug);
    eprintln!("this goes to stderr (like compiler errors)");
    println!("run the cargo version in the repo root: cargo run -- freq <<< 'a a b'");
}
