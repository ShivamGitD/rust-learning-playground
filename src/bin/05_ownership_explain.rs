//! # Ownership (Chapter 4.1)

fn main() {
    // 1. VARIABLE SCOPE & DROP
    {
        let _s = String::from("hello"); // _s is valid from this point forward
        // Do stuff with _s
    } // <--- Scope ends here. Rust automatically calls `drop` and frees the heap memory.

    // 2. MOVE SEMANTICS
    let s1 = String::from("rust");
    let s2 = s1; // Ownership moves to s2.
    // println!("{}", s1); // ERROR: value used here after move
    println!("s2 = {}", s2);

    // 3. CLONING
    let s3 = String::from("cargo");
    let s4 = s3.clone(); // Deep copy. Both s3 and s4 point to different heap allocations.
    println!("s3 = {}, s4 = {}", s3, s4);

    // 4. OWNERSHIP AND FUNCTIONS
    let my_string = String::from("world");
    takes_ownership(my_string); // Ownership MOVES into the function.
    // println!("{}", my_string); // ERROR: my_string is no longer valid here!

    let my_int = 10;
    makes_copy(my_int); // i32 is a Copy type, so it copies into the function.
    println!("{}", my_int); // Valid! my_int can still be used.
}

fn takes_ownership(some_string: String) {
    println!("I now own: {}", some_string);
} // some_string goes out of scope and memory is dropped.

fn makes_copy(some_integer: i32) {
    println!("I have a copy of: {}", some_integer);
}
