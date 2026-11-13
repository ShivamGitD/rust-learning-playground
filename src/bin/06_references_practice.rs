// PRACTICE TEST: Fix the compiler errors using references.

fn main() {
    // Task 1: Fix the code so `word` is not moved into the function.
    // Use an immutable reference instead.
    let word = String::from("book");
    print_word(&word); // <--- FIX THIS (needs a reference)
    println!("I still have the word: {}", word);

    // Task 2: Fix the code so `greeting` can be modified by the function.
    // Both the variable declaration, the function call, and the function signature need fixes.
    let mut greeting = String::from("Hello"); // <--- FIX THIS (needs to be mutable)
    add_exclamation(&mut greeting); // <--- FIX THIS (needs a mutable reference)
    println!("{}", greeting);

    // Task 3: Fix the data race scope issue.
    // You cannot have a mutable reference while an immutable one is still in use.
    let mut data = String::from("data");
    let ref1 = &data;
    println!("ref1: {}", ref1);
    let ref2 = &mut data;

    // Fix this error by moving this println! somewhere else, or changing the references.
    ref2.push_str(" updated");
}

// Task 1 Helper (Change the parameter to take an immutable reference)
fn print_word(w: &str) {
    // <--- FIX THIS
    println!("The word is {}", w);
}

// Task 2 Helper (Change the parameter to take a mutable reference)
fn add_exclamation(some: &mut String) {
    // <--- FIX THIS
    some.push('!');
}
