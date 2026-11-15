//! # Packages, Crates, and Modules (Chapter 7)

// 1. DEFINING MODULES
// We define a module using the `mod` keyword.
mod restaurant {
    // Modules can be nested.
    // We MUST make module `pub` if we want outside code to access it.
    pub mod front_of_house {
        pub fn add_to_waitlist() {
            println!("Customer added to waitlist.");
        }

        pub fn seat_at_table() {
            println!("Customer seated at table.");
        }
    }

    pub mod back_of_house {
        // Struct fields are also private by default
        // You must make the struct `pub` AND its fields `pub`.
        pub struct Breakfast {
            pub toast: String,
            // seasonal_fruit is private, so outside code can't see or change it.
            seasonal_fruit: String,
        }

        impl Breakfast {
            // Because `seasonal_fruit` is private, we need a public associated
            // function to construct the struct from the outside
            pub fn summer(toast: &str) -> Breakfast {
                Breakfast {
                    toast: String::from(toast),
                    seasonal_fruit: String::from("peaches"),
                }
            }

            pub fn display_meal(&self) {
                println!(
                    "Breakfast: {} toast with {}",
                    self.toast, self.seasonal_fruit
                );
            }
        }
    }
}

// 2. THE `use` KEYWORD
// Bringing a path into scope with `use`.
// Idiomatically, we bring the parent module into scope for functions, not the function itself.
use crate::restaurant::front_of_house;
// For structs and enums, it is idiomatic to bring the exact item into scope.
use crate::restaurant::back_of_house::Breakfast;

fn main() {
    // 3. CALLING FUNCTIONS
    // Absolute path (starts from the crate root)
    crate::restaurant::front_of_house::add_to_waitlist();

    // Relative path (starts from where we brought it into scope with `use`)
    front_of_house::seat_at_table();

    // 4. USING STRUCTS WITH PRIVACY
    // We construct it using the public method
    let mut meal = Breakfast::summer("Rye");

    // We can change the public field
    meal.toast = String::from("Wheat");

    // We CANNOT change or read the private field directly:
    // meal.seasonal_fruit = String::from("blueberries"); // <--- ERROR!

    meal.display_meal();
}
