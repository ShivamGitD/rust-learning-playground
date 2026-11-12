// PRACTICE TEST: Fix the compiler errors in this file.

fn main() {
    // Task 1: Fix the `if` condition.
    // Rust does not automatically convert integers to booleans.
    let count = 1;
    if count > 0 {
        println!("Count is greater than zero!");
    }

    // Task 2: Fix the `if` expression assignment.
    // The arms of the `if` and `else` blocks must return the exact same data type.
    let is_fast = true;
    let speed = if is_fast {
        "fast"
    } else {
        "slow" // <--- FIX THIS LINE
    };
    println!("Speed is: {}", speed);

    // Task 3: Stop the infinite loop.
    // Add the keyword needed to stop the loop when `x` reaches 5.
    let mut x = 0;
    loop {
        x += 1;
        println!("x is {}", x);
        if x == 5 {
            break; // <--- FIX THIS LINE (add a keyword to stop the loop)
        }
    }
}
