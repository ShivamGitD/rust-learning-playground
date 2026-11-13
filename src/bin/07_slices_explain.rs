//! # Slices (Chapter 4.3)

fn main() {
    // 1. STRING SLICES (&str)
    let s = String::from("hello world");

    // You can slice using a range [start_index..end_index]
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("{} {}", hello, world);

    // If you start at index 0, you can drop the first number
    let first_word = &s[..5];

    // If you end at the last index, you can drop the last number
    let len = s.len();
    let last_word = &s[6..];

    // You can slice the entire string
    let whole_string = &s[..];

    // Using the variables to satisfy the compiler's unused warnings
    println!(
        "Length: {}, First: {}, Last: {}, Whole: {}",
        len, first_word, last_word, whole_string
    );

    // 2. THE POWER OF SLICES (Safety)
    let my_string = String::from("hello world");
    let word = first_word_slice(&my_string); // `word` gets an immutable borrow here

    // my_string.clear(); // <--- ERROR!
    // The compiler prevents us from clearing the string because `word` is currently
    // holding an immutable reference to a part of it. If we cleared it, `word`
    // would point to invalid memory!

    println!("The first word is: {}", word);

    // 3. ARRAY SLICES
    let a = [10, 20, 30, 40, 50];
    // Slicing an array creates a reference to a contiguous block: &[i32]
    let array_slice = &a[1..3];
    println!("Array slice elements: {:?}", array_slice);
}

// Taking `&str` as a parameter is better than `&String` because it accepts both
// String slices AND literal strings.
fn first_word_slice(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i]; // Return the slice up to the space
        }
    }

    s // If no space is found, return the whole string as a slice
}
