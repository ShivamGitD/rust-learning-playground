//! # More About Cargo and Crates.io (Chapter 14)
//!
//! Notice this file uses `//!` (inner doc comment) at the top to document
//! the enclosing module/file itself.
//!
//! Run with: `cargo run --bin 26_cargo_explain`

// 1. RE-EXPORTING WITH `pub use`
// Internally, our code is organized into `colors::kinds` and `colors::utils`.
// With `pub use`, callers can import `PrimaryColor`, `SecondaryColor`, and `mix`
// directly from the crate root instead of memorizing the internal module tree.
pub use self::colors::kinds::PrimaryColor;
pub use self::colors::kinds::SecondaryColor;
pub use self::colors::utils::mix;

pub mod colors {
    pub mod kinds {
        /// The primary colors according to the RYB color model.
        #[derive(Debug, PartialEq)]
        pub enum PrimaryColor {
            Red,
            Yellow,
            Blue,
        }

        /// The secondary colors according to the RYB color model.
        #[derive(Debug, PartialEq)]
        pub enum SecondaryColor {
            Orange,
            Green,
            Purple,
        }
    }

    pub mod utils {
        use super::kinds::*;

        /// Combines two primary colors in equal amounts to create a secondary color.
        ///
        /// # Examples
        /// (Note: `cargo test --doc` only executes doctests in library crates like `src/lib.rs`.)
        ///
        /// ```
        /// use my_crate::PrimaryColor;
        /// use my_crate::SecondaryColor;
        /// use my_crate::mix;
        ///
        /// let c1 = PrimaryColor::Red;
        /// let c2 = PrimaryColor::Yellow;
        /// assert_eq!(mix(c1, c2), Some(SecondaryColor::Orange));
        /// ```
        pub fn mix(c1: PrimaryColor, c2: PrimaryColor) -> Option<SecondaryColor> {
            match (c1, c2) {
                (PrimaryColor::Red, PrimaryColor::Yellow)
                | (PrimaryColor::Yellow, PrimaryColor::Red) => Some(SecondaryColor::Orange),
                (PrimaryColor::Yellow, PrimaryColor::Blue)
                | (PrimaryColor::Blue, PrimaryColor::Yellow) => Some(SecondaryColor::Green),
                (PrimaryColor::Red, PrimaryColor::Blue)
                | (PrimaryColor::Blue, PrimaryColor::Red) => Some(SecondaryColor::Purple),
                _ => None,
            }
        }
    }
}

// 2. DOCUMENTING ERRORS, PANICS, AND SAFETY
/// Divides `numerator` by `denominator`.
///
/// # Panics
///
/// Panics if `denominator` is `0`.
pub fn strict_divide(numerator: i32, denominator: i32) -> i32 {
    if denominator == 0 {
        panic!("Cannot divide by zero");
    }
    numerator / denominator
}

fn main() {
    // Thanks to `pub use`, we don't need `colors::kinds::PrimaryColor`!
    let mixed = mix(PrimaryColor::Red, PrimaryColor::Yellow);
    println!("Red + Yellow = {:?}", mixed);
    assert_eq!(mixed, Some(SecondaryColor::Orange));

    println!("10 / 2 = {}", strict_divide(10, 2));
}
