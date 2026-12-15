mod garden {
    pub mod vegetables {
        #[derive(Debug)]
        pub struct Asparagus { pub size: u8 }
        impl Asparagus { pub fn new(size: u8) -> Self { Self { size } } }
    }
}
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() -> u8 { 7 }
    }
}
// pub use re-export: callers say `veg::Asparagus`
pub use garden::vegetables::Asparagus as Veg;
fn main() {
    let a = Veg::new(9);
    println!("asparagus size={} waitlist={}", a.size, front_of_house::hosting::add_to_waitlist());
}
