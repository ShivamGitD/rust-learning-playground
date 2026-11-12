//! # Control Flow (Chapter 3.5)

fn main() {
    // ---------------------------------------------------------
    // 1. IF EXPRESSIONS
    // ---------------------------------------------------------
    let number = 7;

    // Notice there are no parentheses around the condition.
    if number < 5 {
        println!("Condition was true");
    } else {
        println!("Condition was false");
    }

    // Because `if` is an expression, we can use it on the right side of a `let`.
    // Both arms MUST return the same type.
    let condition = true;
    let result = if condition { 5 } else { 6 };
    println!("The result is: {}", result);

    // ---------------------------------------------------------
    // 2. LOOP (Infinite Loop)
    // ---------------------------------------------------------
    let mut counter = 0;

    // `loop` can return a value when combined with `break`
    let loop_result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // Returns out of the loop
        }
    };
    println!("The loop returned: {}", loop_result);

    // ---------------------------------------------------------
    // 3. WHILE LOOP
    // ---------------------------------------------------------
    let mut number = 3;
    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }
    println!("LIFTOFF!!!");

    // ---------------------------------------------------------
    // 4. FOR LOOP
    // ---------------------------------------------------------
    let a = [10, 20, 30, 40, 50];

    // This is the safest and most idiomatic way to loop through collections in Rust.
    // It prevents index out-of-bounds panics completely.
    for element in a {
        println!("The value is: {}", element);
    }
}
