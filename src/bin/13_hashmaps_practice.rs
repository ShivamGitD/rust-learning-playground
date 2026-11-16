// PRACTICE TEST: Hash Map operations and safe updating.

use std::collections::HashMap;

fn main() {
    // Task 1: Create a mutable HashMap named `inventory`.
    // <--- FIX THIS (Initialize a new HashMap)
    let mut inventory = HashMap::new();
    // Insert "Apples" with a count of 5.
    // <--- FIX THIS
    inventory.insert(String::from("Apples"), 5);

    // Insert "Bananas" with a count of 10.
    inventory.insert(String::from("Bananas"), 10);
    // <--- FIX THIS

    // Task 2: Safely retrieve the count of "Apples" and print it.
    let apple_key = String::from("Apples");
    // <--- FIX THIS (Use .get() and a match block or unwrap_or to print the count)
    println!(
        "Total apples: {}",
        inventory.get(&apple_key).copied().unwrap_or(0)
    );

    // Task 3: Insert "Oranges" with a count of 20 ONLY if they don't exist.
    // Do not use a traditional `if` statement. Use the `.entry()` API.
    // <--- FIX THIS
    inventory.entry(String::from("Oranges")).or_insert(20);

    // Task 4: The boss just delivered a shipment of 3 more "Apples".
    // Update the "Apples" count by adding 3 to its current value.
    // HINT: Use .entry().or_insert(0) to get a mutable reference, then dereference it.
    // <--- FIX THIS
    let apples_count = inventory.entry(String::from("Apples")).or_insert(0);
    *apples_count += 3;

    // To satisfy the linter, print the final inventory
    println!("Final Inventory: {:?}", inventory);
}
