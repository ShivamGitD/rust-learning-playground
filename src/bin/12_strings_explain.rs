//! # Strings (Chapter 8.2)

fn main() {
    // 1. CREATING STRINGS
    let mut s1 = String::new();

    // Converting a string literal (&str) to a String
    let data = "initial contents";
    let s2 = data.to_string();

    // Using String::from
    let mut s3 = String::from("lo");

    // 2. UPDATING STRINGS
    s1.push_str("Hello ");
    s1.push('!');

    s3.insert_str(0, "hel");
    println!("s1: {}, s2: {}, s3: {}", s1, s2, s3);

    // 3. CONCATENATION (The `+` operator)
    let hello = String::from("Hello, ");
    let world = String::from("world!");

    // The `+` operator uses a method that looks like:
    // fn add(self, s: &str) -> String
    // Therefore, it TAKES OWNERSHIP of the first string.
    let combined = hello + &world;

    // println!("{}", hello); // <--- ERROR! `hello` has been moved.
    println!("Combined: {}", combined);
    println!("World is still valid: {}", world); // `world` was only borrowed

    // 4. CONCATENATION (The `format!` macro)
    let t1 = String::from("tic");
    let t2 = String::from("tac");
    let t3 = String::from("toe");

    // format! does NOT take ownership of any of its parameters!
    let game = format!("{}-{}-{}", t1, t2, t3);
    println!("Game: {}", game);
    println!("I can still use t1! {}", t1);

    // 5. UTF-8 AND INDEXING
    let hindi = "नमस्ते";
    let crab = "🦀";

    // let first_letter = hindi[0]; // <--- ERROR! Rust prevents direct indexing
    // Why? Because UTF-8 characters are variable length. `hindi` is 18 bytes long,
    // not 6! If you took byte 0, you would get a broken piece of a character.

    // To read characters safely, use .chars()
    for c in hindi.chars() {
        println!("Char: {}", c);
    }

    // Or you can look at the raw bytes
    for b in crab.bytes() {
        println!("Crab byte: {}", b);
    }
}
