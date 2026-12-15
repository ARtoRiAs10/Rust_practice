// Book 20.1 companion: parsing the request line without a server/framework.
fn request_target(request: &str) -> Option<&str> {
    let mut parts = request.split_whitespace();
    let _method = parts.next()?;
    parts.next()
}
fn main() {
    let cases = ["GET / HTTP/1.1", "POST /submit?q=rust HTTP/1.1", "garbage"];
    for c in cases {
        println!("{c:?} -> target={:?}", request_target(c));
    }
    assert_eq!(request_target("GET /about HTTP/1.1"), Some("/about"));
    println!("parsing assertions passed");
}
