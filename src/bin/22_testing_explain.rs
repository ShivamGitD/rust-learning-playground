//! # Writing Automated Tests (Chapter 11)

pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

// Private function — still testable by unit tests in the same file!
fn internal_adder(a: i32, b: i32) -> i32 {
    a + b
}

pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Division by zero is not allowed");
    }
    a / b
}

fn main() {
    println!(
        "Running internal_adder to remove dead code warning: {}",
        internal_adder(3, 4)
    );
    println!("Run `cargo test --bin 22_testing_explain` to see the tests in action.");
}

// `#[cfg(test)]` ensures this module is ONLY compiled during `cargo test`.
#[cfg(test)]
mod tests {
    // Brings all parent items (including private ones) into scope.
    use super::*;

    // 1. Basic `assert!` with a custom failure message
    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(
            larger.can_hold(&smaller),
            "Larger rectangle should be able to hold smaller rectangle"
        );
    }

    // 2. Testing a private helper function directly
    #[test]
    fn test_internal_adder() {
        assert_eq!(internal_adder(2, 3), 5);
        assert_ne!(internal_adder(2, 3), 6);
    }

    // 3. Verifying expected panics
    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_divide_by_zero_panics() {
        divide(10, 0);
    }

    // 4. Returning `Result<T, E>` to allow the `?` operator inside tests
    #[test]
    fn test_parse_port() -> Result<(), String> {
        let port: u16 = "8080"
            .parse()
            .map_err(|_| String::from("Failed to parse port"))?;
        assert_eq!(port, 8080);
        Ok(())
    }

    // 5. Ignoring expensive tests by default (run with `cargo test -- --ignored`)
    #[test]
    #[ignore]
    fn expensive_test() {
        assert_eq!(internal_adder(100, 200), 300);
    }
}
