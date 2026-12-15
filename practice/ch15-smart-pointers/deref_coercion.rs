// Book 15.2: Deref coercion — Box<str>/&String become &str where expected.
fn print_str(s: &str) { println!("len={} val={s:?}", s.len()); }
fn main() {
    let boxed: Box<String> = Box::new(String::from("coerced"));
    print_str(&boxed);               // &Box<String> -> &String -> &str, automatically
    print_str("literal");
    let s = String::from("owned");
    print_str(&s);
}
