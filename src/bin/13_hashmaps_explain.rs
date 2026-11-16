//! # Hash Maps (Chapter 8.3)

// HashMaps are not in the prelude! We must import them.
use std::collections::HashMap;

fn main() {
    // 1. CREATION AND INSERTION
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // 2. OWNERSHIP
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);

    // The line below would cause a compile error because `field_name` was MOVED into the map.
    // println!("Field name was: {}", field_name);

    // 3. RETRIEVAL
    let team_name = String::from("Blue");

    // .get() takes a reference to the key, and return an Option<&V>
    match scores.get(&team_name) {
        Some(score) => println!("Blue team score: {}", score),
        None => println!("Blue team has no score"),
    }

    // 4. UPDATING: Overwriting
    scores.insert(String::from("Blue"), 25);

    // 5. UPDATING: Insert ONLY if the key has no value
    // .entry() checks if the key exists. .or_insert() adds the value if it's missing.
    scores.entry(String::from("Yellow")).or_insert(50); // Will NOT overwrite
    scores.entry(String::from("Red")).or_insert(50);

    // 6. UPDATING: Based on the old value (Classic word counter)
    let text = "hello world wonderful world";
    let mut word_counts = HashMap::new();

    for word in text.split_whitespace() {
        // .or_insert() returns a mutable reference (&mut V) to the value
        let count = word_counts.entry(word).or_insert(0);
        // We use the dereference operator (*) to mutate the underlying integer
        *count += 1;
    }

    println!("Word counts: {:?}", word_counts);
    println!("Final scores: {:?}", scores);
}
