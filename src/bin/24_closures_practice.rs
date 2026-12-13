// PRACTICE TEST: Closure syntax, environment capture (`&T`, `&mut T`, `move`), and `Fn` trait bounds.
use std::thread;

fn main() {
    // Task 1: Define a closure `add_tax` that captures `tax_rate` from the environment
    // and takes a `price: f64` parameter, returning `price + (price * tax_rate)`.
    let tax_rate = 0.18;
    let add_tax = |price| price + (price * tax_rate); // <--- FIX THIS: |price: f64| ...

    println!("Price with tax: {:.2}", add_tax(100.0));

    // Task 2: Define a mutable closure `increment_counter` (no parameters `||`)
    // that captures `counter` mutably and adds `1` to it each time it is called.
    let mut counter = 0;
    let mut increment_counter = || counter += 1;
    // <--- FIX THIS: Define `let mut increment_counter = ...` and call it twice.
    increment_counter();
    increment_counter();

    println!("Counter after 2 calls: {}", counter);
    assert_eq!(counter, 2);

    // Task 3: Spawn a thread using `std::thread::spawn` that takes ownership of `secret_code`
    // using the `move` keyword and prints it. Remember to call `.join().unwrap()`.
    let secret_code = String::from("RUST-2026");
    // <--- FIX THIS: std::thread::spawn(move || ...)
    thread::spawn(move || println!("The secret_code is : {}", secret_code))
        .join()
        .unwrap();

    // Task 4: Complete the `transform` function below so it accepts a closure `op`
    // implementing `Fn(i32) -> i32`, then call `transform` with a closure that doubles its input.
    let doubled = transform(21, |x| x * 2); // <--- FIX THIS
    println!("Doubled: {}", doubled);
    assert_eq!(doubled, 42);
}

// <--- FIX THIS: Add generic type parameter `F` with bound `F: Fn(i32) -> i32`
fn transform<F>(value: i32, op: F) -> i32
where
    F: Fn(i32) -> i32,
{
    op(value)
}
