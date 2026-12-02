// PRACTICE TEST: Unit tests, custom panic checks, Result tests, and private function testing.

pub struct User {
    username: String,
    age: u8,
}

impl User {
    pub fn new(username: String, age: u8) -> Result<Self, String> {
        if !is_valid_username(&username) {
            return Err(String::from("Username must be at least 3 characters"));
        }
        if age < 13 {
            panic!("User must be at least 13 years old");
        }
        Ok(Self { username, age })
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn age(&self) -> u8 {
        self.age
    }
}

// Private helper function
fn is_valid_username(name: &str) -> bool {
    name.len() >= 3 && !name.contains(' ')
}

fn main() {
    println!("Run `cargo test --bin 22_testing_practice` to execute the tests.");
}

#[cfg(test)]
mod tests {
    use super::*;

    // Task 1: Write a unit test `test_private_username_validator` that directly tests
    // the private `is_valid_username` function:
    // - "shivam" should return true
    // - "ab" should return false
    // - "bad name" should return false
    // <--- FIX THIS
    #[test]
    fn test_private_username_validator() {
        assert!(is_valid_username("shivam"));
        assert!(!is_valid_username("ab"));
        assert!(!is_valid_username("bad name"));
    }

    // Task 2: Write a test `test_valid_user_creation` that returns `Result<(), String>`.
    // Use `?` on `User::new(String::from("rustacean"), 22)` and assert `user.username() == "rustacean"`.
    // <--- FIX THIS
    #[test]
    fn test_valid_user_creation() -> Result<(), String> {
        let user = User::new(String::from("rustacean"), 22)?;
        assert_eq!(user.username(), "rustacean");
        Ok(())
    }

    // Task 3: Write a test `test_underage_panics` using `#[should_panic(expected = "...")]`
    // to verify `User::new` panics when age is 10.
    // <--- FIX THIS
    #[test]
    #[should_panic(expected = "User must be at least 13 years old")]
    fn test_underage_panics() {
        let _ = User::new(String::from("panicer"), 10);
    }

    // Task 4: Write a test `test_short_username_returns_err` that verifies
    // `User::new(String::from("hi"), 20).is_err()` is true.
    // <--- FIX THIS
    #[test]
    fn test_short_username_returns_err() {
        assert!(User::new(String::from("hi"), 20).is_err());
    }
}
