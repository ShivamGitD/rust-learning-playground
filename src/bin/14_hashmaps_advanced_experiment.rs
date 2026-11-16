//! # Advanced Hash Maps Experiment (Topic 14)

use std::collections::HashMap;

// 2. Requires adding `indexmap = "2.0"` to Cargo.toml
use indexmap::IndexMap;

fn main() {
    println!("--- HashMap Iteration Order Experiment ---");

    // We create a standard HashMap
    let mut servers = HashMap::new();

    // Insert several values sequentially
    servers.insert("Server 1", "Online");
    servers.insert("Server 2", "Online");
    servers.insert("Server 3", "Offline");
    servers.insert("Server 4", "Maintenance");
    servers.insert("Server 5", "Online");

    println!("Attempting to print servers sequentially...\n");

    // Iterate over the HashMap
    for (name, status) in &servers {
        println!("{}: {}", name, status);
    }

    println!("\nNotice the order they printed in!");
    println!(
        "Action: Run this file 3 or 4 times in a row. You will see the order change every time due to the randomized SipHash algorithm."
    );

    println!();

    println!("---The Standard Library Way (Sort the Keys First)---");

    let mut inventory = HashMap::new();
    inventory.insert("Bananas", 10);
    inventory.insert("Apples", 5);
    inventory.insert("Oranges", 20);

    // 1. Extract keys into a Vector
    let mut keys: Vec<&str> = inventory.keys().copied().collect();

    // 2. Sort the Vector alphabetically
    keys.sort();

    // 3. Iterate over the sorted keys to access the map
    for key in keys {
        // We know the key exists, so it is safe to unwrap or just use the index operator
        println!("{}: {}", key, inventory[key]);
    }
    println!();
    println!("---The Industry Standard Crate (indexmap)---");

    let mut inventory = IndexMap::new();
    inventory.insert("Bananas", 10); // Inserted 1st
    inventory.insert("Apples", 5); // Inserted 2nd
    inventory.insert("Oranges", 20); // Inserted 3rd

    // This will ALWAYS print Bananas, then Apples, then Oranges
    // it iterates in insertion order (first in, first out) instead of random order.
    for (key, value) in &inventory {
        println!("{}: {}", key, value);
    }
}
