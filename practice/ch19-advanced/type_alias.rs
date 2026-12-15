// Book 19.3: type aliases and the never type.
type Kilometers = i32;
type BoxedResult<T> = Result<T, Box<dyn std::error::Error>>;
fn always_fail() -> BoxedResult<u32> { Err("demo error".into()) }
fn main() {
    let d: Kilometers = 5;
    println!("{d} km (alias is transparent — same type as i32)");
    println!("always_fail() = {:?}", always_fail().map_err(|e| e.to_string()));
    // fn diverges() -> ! { panic!() }  // never type: function never returns normally
}
