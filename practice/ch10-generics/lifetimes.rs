fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
struct Excerpt<'a> { part: &'a str }
fn main() {
    let s1 = String::from("long string is long");
    let r = longest("short", &s1);
    println!("longest={r}");
    let novel = "Call me Ishmael. Some years ago...";
    let first = novel.split('.').next().unwrap();
    println!("excerpt={}", Excerpt { part: first }.part);
}
