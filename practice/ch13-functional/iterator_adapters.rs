// Book 13.2: adapters (map/filter/zip/enumerate/take) are lazy until consumed.
#[derive(Debug, PartialEq, Clone)]
struct Shoe { size: u32, style: String }
fn shoes_in_size(shoes: Vec<Shoe>, wanted: u32) -> Vec<Shoe> {
    shoes.into_iter().filter(|s| s.size == wanted).collect()
}
fn main() {
    let shoes = vec![
        Shoe { size: 10, style: "sneaker".into() },
        Shoe { size: 13, style: "sandal".into() },
        Shoe { size: 10, style: "boot".into() },
    ];
    println!("size 10: {:?}", shoes_in_size(shoes.clone(), 10));
    let zipped: Vec<_> = (0..3).zip(['a', 'b', 'c']).enumerate().collect();
    println!("zip+enumerate: {zipped:?}");
}
