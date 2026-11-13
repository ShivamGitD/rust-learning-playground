// PRACTICE TEST: Fix the compiler errors using slices.

fn main() {
    // Task 1: Create a slice containing just the word "Rust".
    let phrase = String::from("Learning Rust is fun");
    let rust_slice = &phrase[9..13]; // <--- FIX THIS (Use [start..end] syntax)
    println!("Extracted word: {}", rust_slice);

    // Task 2: Fix the function signature. It is currently trying to return an owned String.
    // It should return a string slice instead.
    let text = String::from("Find the space");
    let first = get_first_word(&text);
    println!("First word: {}", first);

    // Task 3: Create an array slice of the last two elements.
    let numbers = [100, 200, 300, 400];
    let last_two = numbers; // <--- FIX THIS (Use [start..end] syntax)
    println!("Last two numbers: {:?}", last_two);
}

// Task 2 Helper: Change the return type to be a string slice reference.
fn get_first_word(s: &str) -> &str {
    // <--- FIX THIS return type
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    s
}
