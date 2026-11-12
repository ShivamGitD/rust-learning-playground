//! # Data Types (Chapter 3.2)
//!
//! Rust is statically typed. It usually infers types, but if multiple
//! types are possible (like when parsing a string to a number), we MUST
//! add a type annotation.

fn main() {
    // ---------------------------------------------------------
    // 1. SCALAR TYPES (Single Values)
    // ---------------------------------------------------------

    // Integer (Default is i32). 'u' means unsigned (positive only), 'i' means signed.
    let age: u8 = 24;

    // Floating point (Default is f64 for better precision).
    let weight: f32 = 65.5;

    // Boolean
    let is_learning_rust: bool = true;

    // Character (Uses single quotes, represents a 4-byte Unicode scalar)
    let heart_eyed_cat: char = '😻';

    println!(
        "Cat: {}, Age: {}, Weight: {}, Learning: {}",
        heart_eyed_cat, age, weight, is_learning_rust
    );

    // ---------------------------------------------------------
    // 2. COMPOUND TYPES (Multiple Values)
    // ---------------------------------------------------------

    // TUPLES: Fixed length, can have mixed data types.
    let person: (&str, i32, f64) = ("Shivam", 25, 5.9);

    // Accessing tuple data via Destructuring
    let (name, person_age, height) = person;
    println!("Name: {}, Age: {}, Height: {}", name, person_age, height);

    // Accessing tuple data via Dot Notation
    println!("Person's age from dot notation: {}", person.1);

    // ARRAYS: Fixed length, MUST have the exact same data type.
    // Stored on the Stack. Useful when you know exactly how many elements there are.
    let months: [&str; 3] = ["Jan", "Feb", "Mar"];

    // Accessing array data via index (zero-based)
    println!("First month is: {}", months[0]);

    // This creates an array of 5 elements, all set to the value 3: [3, 3, 3, 3, 3]
    let repeated_array = [3; 5];
    println!("Repeated array first element: {}", repeated_array[0]);
}
