//! # Functions (Chapter 3.3)
//!
//! This file demonstrates how to define functions, pass arguments,
//! and the crucial difference between Statements and Expressions.

fn main() {
    // ---------------------------------------------------------
    // 1. BASIC FUNCTION CALL
    // ---------------------------------------------------------
    print_labeled_measurement(5, 'h');

    // ---------------------------------------------------------
    // 2. STATEMENTS VS EXPRESSIONS
    // ---------------------------------------------------------
    // Creating a variable with `let` is a Statement. It returns nothing.
    // let x = (let y = 6); // <--- ERROR: `let y = 6` does not return a value.

    // A block `{}` is an Expression. It evaluates to the last line inside it.
    let y = {
        let x = 3;
        x + 1 // <--- Notice the lack of a semicolon! This makes it an Expression.
    };
    println!("The value of y (from the block expression) is: {}", y);

    // ---------------------------------------------------------
    // 3. FUNCTIONS WITH RETURN VALUES
    // ---------------------------------------------------------
    let five = return_five();
    println!("The function returned: {}", five);
}

// Parameters MUST have explicit type annotations.
fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {}{}", value, unit_label);
}

// The return type is specified using an arrow `->`
fn return_five() -> i32 {
    5 // Expression returning 5. (If we put 5;, it would return the empty unit type `()`)
}
