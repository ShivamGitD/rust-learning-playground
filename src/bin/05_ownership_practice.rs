// PRACTICE TEST: Fix the compiler errors in this file.

fn main() {
    // Task 1: Fix the code so both variables can be printed.
    // Hint: You need to create a deep copy of the heap data.
    let s1 = String::from("apple");
    let s2 = s1.clone(); // <--- Modify this line
    println!("s1 is {} and s2 is {}", s1, s2);

    // Task 2: Fix the code so `message` can still be used after the function call.
    // Hint: Look at how `take_and_give_back` returns a value. You need to reassign `message`.
    let message = String::from("hello world");
    let message = take_and_give_back(message); // <--- Modify this line
    println!("The message is still: {}", message);
}

// Do not modify this function
fn take_and_give_back(a_string: String) -> String {
    println!("Processing: {}", a_string);
    a_string // Returns ownership back to the caller
}
