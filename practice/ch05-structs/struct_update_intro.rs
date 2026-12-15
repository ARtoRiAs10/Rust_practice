// Book 5.1-5.3 companion: struct update syntax + deriving traits.
#[derive(Debug, Clone, PartialEq)]
struct User { username: String, email: String, active: bool }
fn main() {
    let u1 = User { username: "ada".into(), email: "ada@example.com".into(), active: true };
    let u2 = User { email: "grace@example.com".into(), ..u1.clone() }; // move rest from u1
    println!("u1={u1:?}\nu2={u2:?}\nequal=false (emails differ): {}", u1 == u2);
}
