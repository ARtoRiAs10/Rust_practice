// Book 7.3-7.4 worked example as ONE file: module tree, pub, super::, crate:: paths.
// In a Cargo project this becomes src/lib.rs with `pub mod front_of_house;` etc. (see modules.rs).
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
        fn seat_at_table() {}
    }
    pub fn eat_at_restaurant() {
        super::back_of_house::cook_order();
        crate::front_of_house::hosting::add_to_waitlist();
    }
}
mod back_of_house {
    pub fn cook_order() {}
    pub struct Breakfast { pub toast: String, seasonal_fruit: String }
    impl Breakfast {
        pub fn summer(toast: &str) -> Self {
            Self { toast: toast.into(), seasonal_fruit: "peaches".into() }
        }
    }
}
fn main() {
    front_of_house::eat_at_restaurant();
    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat"); // pub field: ok. seasonal_fruit is private: not touchable here.
    println!("meal toast={} — restaurant example compiled (ch.7-03)", meal.toast);
}
