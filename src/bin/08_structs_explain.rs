//! # Structs (Chapter 5)

// 1. DEFINING A STRUCT
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

// 2. TUPLE STRUCTS (Named tuples without named fields)
struct Color(i32, i32, i32);

// 3. IMPLEMENTATION BLOCKS
impl User {
    // ASSOCIATED FUNCTION: No &self. Called with User::build(...)
    fn build(email: String, username: String) -> User {
        User {
            active: true,
            username, // Field Init Shorthand: Because parameter and field names match
            email,
            sign_in_count: 1,
        }
    }

    // METHOD: Takes &self. Called with user_instance.display_info()
    fn display_info(&self) {
        println!(
            "User: {} ({}) - Active: {} - Total signin: {}",
            self.username, self.email, self.active, self.sign_in_count
        );
    }
}

fn main() {
    // Instantiating a Struct (Must be mutable to change ANY field)
    let mut user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
        sign_in_count: 1,
    };

    // Calling a Method
    user1.display_info();

    // Changing a field value
    user1.email = String::from("new_email@example.com");
    println!("Updated user1 email: {}", user1.email);

    // Using the Associated Function
    let user_built = User::build(String::from("auto@example.com"), String::from("autobot"));
    user_built.display_info();

    // Struct Update Syntax (Copies remaining data from user1)
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1 // Fills `active`, `username`, and `sign_in_count` from user1
    };

    // Note: Because `username` (a String) moved to user2, user1 is now partially invalid!
    // We can no longer use `user1.username` or `user1.display_info()`.
    println!("User2 created with username: {}", user2.username);

    // Instantiating a Tuple Struct
    let black = Color(0, 0, 0);
    println!("Black color RGB: {}, {}, {}", black.0, black.1, black.2);
}
