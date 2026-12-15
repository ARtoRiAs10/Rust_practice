fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}
fn main() {
    let sentence = String::from("hello rust book");
    println!("first={} whole={}", first_word(&sentence), first_word("single"));
    let a = [1, 2, 3, 4, 5];
    println!("middle slice={:?}", &a[1..3]);
}
