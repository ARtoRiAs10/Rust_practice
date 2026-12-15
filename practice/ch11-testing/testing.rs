fn add(a: i32, b: i32) -> i32 { a + b }
fn main() { println!("2+3={} (run with rustc --test for the test suite)", add(2, 3)); }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_adds() { assert_eq!(add(2, 3), 5); }
    #[test]
    fn it_reports_values_on_failure() { assert_eq!(add(2, 2), 4, "add should be boring and correct"); }
    #[test]
    #[should_panic(expected = "overflow")]
    fn it_panics() { panic!("overflow demo"); }
}
