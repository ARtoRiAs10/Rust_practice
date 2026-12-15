use std::env;
fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(query)).collect()
}
fn search_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let q = query.to_lowercase();
    contents.lines().filter(|line| line.to_lowercase().contains(&q)).collect()
}
const CORPUS: &str = "Rust is fast\nRust is safe\nlearning by doing\nborrowed wisdom";
fn main() {
    let args: Vec<String> = env::args().collect();
    let query = args.get(1).map(String::as_str).unwrap_or("Rust");
    let contents = args.get(2).and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_else(|| CORPUS.to_string());
    let insensitive = env::var("CASE_INSENSITIVE").is_ok();
    let hits = if insensitive { search_insensitive(query, &contents) } else { search(query, &contents) };
    println!("query={query:?} insensitive={insensitive} hits={}", hits.len());
    for h in hits { println!("{h}"); }
}
