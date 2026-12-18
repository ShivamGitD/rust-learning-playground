//! # Practice: Doc Comments, `pub use` Re-exports, and Public API Design
//! Run with:  `cargo run --bin 26_cargo_practice`
//! Test with: `cargo test --bin 26_cargo_practice`

// Task 1: Add `pub use` statements right here so `Unit` and `convert_temp`
// can be imported directly from the top level (without writing `internal::models::Unit`
// or `internal::math::convert_temp`).
// <--- FIX THIS
pub use internal::math::convert_temp;
pub use internal::models::Unit;

pub mod internal {
    pub mod models {
        // Task 2: Add a `///` doc comment describing `Unit` and its variants.
        /// A Unit enum
        #[derive(Debug, PartialEq, Clone, Copy)]
        pub enum Unit {
            /// Unit temperature => Celsius, Fahrenheit
            Celsius,
            Fahrenheit,
        }
    }

    pub mod math {
        use super::models::Unit;

        // Task 3: Add a `///` doc comment for `convert_temp` that includes:
        // - A one-line summary
        // - An `# Examples` section with a fenced ```rust code block
        // Then implement the conversion:
        // - Celsius -> Fahrenheit: (value * 9.0 / 5.0) + 32.0
        // - Fahrenheit -> Celsius: (value - 32.0) * 5.0 / 9.0
        /// testing convert_temp for temperature conversion
        /// # Examples
        /// ```rust
        /// use my_crate::{convert_temp, Unit};
        /// assert!((convert_temp(100.0, Unit::Celsius) - 212.0).abs() < f64::EPSILON);
        /// ```
        pub fn convert_temp(value: f64, from: Unit) -> f64 {
            match from {
                Unit::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
                Unit::Celsius => (value * 9.0 / 5.0) + 32.0,
            }
        }
    }
}

fn main() {
    // Task 4: After adding `pub use` in Task 1, these lines should compile cleanly
    // without referencing `internal::...`!
    let boiling_f = convert_temp(100.0, Unit::Celsius);
    let freezing_c = convert_temp(32.0, Unit::Fahrenheit);

    println!("100°C = {:.1}°F", boiling_f);
    println!("32°F  = {:.1}°C", freezing_c);

    assert!((boiling_f - 212.0).abs() < f64::EPSILON);
    assert!((freezing_c - 0.0).abs() < f64::EPSILON);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_celsius_to_fahrenheit() {
        assert!((convert_temp(0.0, Unit::Celsius) - 32.0).abs() < f64::EPSILON);
        assert!((convert_temp(100.0, Unit::Celsius) - 212.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_fahrenheit_to_celsius() {
        assert!((convert_temp(32.0, Unit::Fahrenheit) - 0.0).abs() < f64::EPSILON);
        assert!((convert_temp(212.0, Unit::Fahrenheit) - 100.0).abs() < f64::EPSILON);
    }
}
