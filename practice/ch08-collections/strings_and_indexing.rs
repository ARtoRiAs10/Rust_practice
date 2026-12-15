// Book 8.2: strings are UTF-8 byte vectors — indexing panics, iterate chars/bytes instead.
fn main() {
    let s = String::from("héllo");
    let chars: Vec<char> = s.chars().collect();
    let bytes: Vec<u8> = s.bytes().collect();
    println!("chars={chars:?} (count {}) bytes={bytes:?} (count {})", chars.len(), bytes.len());
    // s[0] does NOT compile — String does not implement Index<usize> (by design).
    println!("slices are explicit: first byte slice={:?} (index 2 would panic: not a char boundary — try it!)", &s[..1]);
    let joined = ["Rust", "Book", "ch8"].join("-");
    println!("join={joined} replace={}", joined.replace('-', " "));
}
