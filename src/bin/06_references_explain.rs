//! # References and Borrowing (Chapter 4.2)

fn main() {
    // 1. IMMUTABLE REFERENCES (&)
    let s1 = String::from("hello");

    // We pass a REFERENCE to s1, not s1 itself.
    // s1 retains ownership.
    let len = calculate_length(&s1);

    println!("The length of '{}' is {}.", s1, len); // s1 is still totally valid!

    // 2. MUTABLE REFERENCES (&mut)
    let mut s2 = String::from("hello");
    change(&mut s2); // We must explicitly pass a mutable reference
    println!("Changed string: {}", s2);

    // 3. THE BIG RULE (Preventing Data Races)
    let mut s3 = String::from("rust");

    let r1 = &s3; // No problem
    let r2 = &s3; // No problem
    println!("{} and {}", r1, r2); // r1 and r2 are used for the last time here.

    // This is valid ONLY because r1 and r2 are never used again after the line above.
    // If we tried to print r1 after defining r3, the compiler would panic.
    let r3 = &mut s3;
    r3.push_str(" is awesome");
    println!("{}", r3);
}

// The parameter takes `&str`, meaning it borrows the data but doesn't own it.
fn calculate_length(s: &str) -> usize {
    s.len()
} // Here, s goes out of scope. But because it doesn't own the data, nothing is dropped.

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
