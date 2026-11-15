// PRACTICE TEST: Fix the string manipulation and ownership errors.

fn main() {
    // Task 1: Append " Rust" to the string.
    let mut greeting = String::from("Hello");
    // <--- FIX THIS (Use a method to add the string slice " Rust")
    greeting.push_str(" Rust");

    // Task 2: Fix the concatenation.
    let part1 = String::from("This is ");
    let part2 = String::from("awesome!");

    // We want to combine them, but we need to print `part1` afterward.
    // The `+` operator would destroy `part1`.
    let full_sentence = format!("{}{}", part1, part2); // <--- FIX THIS (Use the format! macro)

    println!("Combined: {}", full_sentence);
    println!("Original part1: {}", part1); // This must compile!

    // Task 3: Safely count the characters.
    let word = String::from("🚀Rust");

    // This currently prints the number of bytes (8), not the number of characters (5).
    // FIX THIS line to count characters instead of bytes.
    let char_count = word.chars().count();

    println!("The word '{}' has {} characters.", word, char_count);
}
