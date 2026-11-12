// PRACTICE TEST: Fix the compiler errors in this file.

fn main() {
    // Task 1: Fix the function call or signature.
    print_greeting("Shivam");

    // Task 2: Make this function return a value correctly.
    let result = multiply_by_two(10);
    println!("10 * 2 = {}", result);

    // Task 3: Fix the scoping block expression so `y` becomes 15.
    let y = {
        let x = 10;
        x + 5 // <--- FIX THIS LINE
    };
    println!("y is: {}", y);
}

// Task 1 FIX: Add the missing type annotation for `name`.
// (Hint: String literals are of type `&str`)
fn print_greeting(name: &str) {
    println!("Hello, {}!", name);
}

// Task 2 FIX: Add the missing return type and fix the expression.
fn multiply_by_two(num: i32) -> i32 {
    num * 2 // <--- FIX THIS LINE (It currently has a semicolon, making it a statement)
}
