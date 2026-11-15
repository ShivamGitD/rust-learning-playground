//! # Vectors (Chapter 8.1)

fn main() {
    // 1. CREATING VECTORS
    // Using Vec::new() requires mutability if we plan to add elements
    // let mut v1: Vec<i32> = Vec::new();
    let mut v1: Vec<i32> = vec![10];
    v1.push(20);

    // Using the vec! macro is the most common way to create a vector with initial values
    let mut v2 = vec![1, 2, 3];

    // 2. READING ELEMENTS
    // Direct index (Safe only if you are 100% sure it exists)
    let third = &v2[2];
    println!("The third element is {}", third);

    // Using .get() returns an Option (Safe for uncertain indexes)
    match v1.get(1) {
        Some(val) => println!("The second element of v1 is {}", val),
        None => println!("There is no second element."),
    }

    match v1.get(99) {
        Some(val) => println!("This won't print: {}", val),
        None => println!("Safely caught the out of bounds error!"),
    }

    // 3. ITERATING IMMUTABLY
    for i in &v2 {
        println!("Immutable read before change: {}", i);
    }

    // 4. ITERATING MUTABLY (The Dereference operator `*`)
    for i in &mut v2 {
        // `i` is of type `&mut i32`. We use `*` to follow the pointer
        // to the heap and change the actual integer.
        *i += 50;
    }

    // Read again to prove they changed and satisfy the compiler!
    for i in &v2 {
        println!("Mutated read: {}", i);
    }
}
