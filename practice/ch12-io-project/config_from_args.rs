// Book 12.1-12.2: Config::new taking an iterator (testable arg parsing, no env::args inside).
struct Config { query: String, path: String }
impl Config {
    fn new<I: Iterator<Item = String>>(mut args: I) -> Result<Config, &'static str> {
        args.next(); // program name
        let query = args.next().ok_or("Didn't get a query string")?;
        let path = args.next().ok_or("Didn't get a file path")?;
        Ok(Config { query, path })
    }
}
fn main() {
    let fallback = ["minigrep", "Rust", "poem.txt"];
    match Config::new(fallback.iter().map(|s| s.to_string()).collect::<Vec<_>>().into_iter()) {
        Ok(c) => println!("parsed query={:?} path={:?} (in real minigrep.rs this comes from env::args)", c.query, c.path),
        Err(e) => eprintln!("error: {e}"),
    }
}
