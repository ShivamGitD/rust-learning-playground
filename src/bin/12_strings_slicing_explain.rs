//! # String Slicing Alternatives (Chapter 8.2 Extension)

fn main() {
    let hindi_word = "नमस्ते";
    let russian_word = "Здравствуйте";

    // ================================================================
    // OPTION 1: Iterator Chaining (Safe but allocates a new String)
    // ================================================================
    println!("--- Option 1: .chars() ---");

    // We want to skip the first character and take the next two.
    // `.collect()` gathers the iterator results into a brand new heap-allocated String.
    let safe_slice: String = hindi_word.chars().skip(1).take(2).collect();

    println!("Original: {}", hindi_word);
    println!("Sliced (skip 1, take 2): {}", safe_slice);

    // ================================================================
    // OPTION 2: .char_indices() (Zero allocation, high performance)
    // ================================================================
    println!("\n--- Option 2: .char_indices() ---");

    // We want the first two characters of the Russian word.
    // We find the exact byte index where the 3rd character (index 2) STARTS.
    // .nth(2) returns an Option<(usize, char)>. We unwrap it to get the tuple.
    let (safe_byte_index, _character) = russian_word.char_indices().nth(2).unwrap();

    // Now we can safely use standard byte slicing because we KNOW the boundary is exact.
    // This creates a lightweight &str reference, no heap allocation required!
    let reference_slice = &russian_word[0..safe_byte_index];

    println!("Original: {}", russian_word);
    println!("Safe byte index for 3rd char: {}", safe_byte_index);
    println!("Sliced (&str): {}", reference_slice);
}
