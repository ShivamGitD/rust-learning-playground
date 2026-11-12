//! # Variables and Mutability (Chapter 3.1)
//!
//! Rust prioritizes safety. By making variables immutable by default,
//! the compiler guarantees that data won't change unexpectedly.

fn main() {
    // ---------------------------------------------------------
    // 1. IMMUTABILITY VS MUTABILITY
    // ---------------------------------------------------------
    let immutable_var = 10;
    // immutable_var = 15; // <--- ERROR: cannot assign twice to immutable variable
    println!("Immutable variable: {}", immutable_var);

    let mut mutable_var = 5;
    println!("Mutable (Before): {}", mutable_var);
    mutable_var = 6; // Valid because of `mut`
    println!("Mutable (After): {}", mutable_var);

    // ---------------------------------------------------------
    // 2. CONSTANTS
    // ---------------------------------------------------------
    // Constants are evaluated at compile time.
    // They MUST have an explicit type (e.g., u32).
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("Constant: {}", THREE_HOURS_IN_SECONDS);

    // ---------------------------------------------------------
    // 3. SHADOWING
    // ---------------------------------------------------------
    // Shadowing uses `let` again. It creates a brand new variable,
    // allowing us to change the data type.

    let spaces = "   "; // Type is a string slice (&str)

    // We shadow `spaces` to hold an integer (usize) instead of a string.
    let spaces = spaces.len();
    println!("Number of spaces: {}", spaces);

    // If we tried this with `mut`, it would fail:
    // let mut spaces_mut = "   ";
    // spaces_mut = spaces_mut.len(); // <--- ERROR: expected &str, found usize
}
