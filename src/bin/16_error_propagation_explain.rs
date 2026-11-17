//! # Error Propagation (Chapter 9.2)

use std::fs::File;
use std::io::{self, Read};

// 1. THE VERBOSE WAY (Using match)
// Notice the return type: Result<String, io::Error>
// fn read_file_verbose() -> Result<String, io::Error> {
//     let file_result = File::open("config.txt");
//
//     let mut file = match file_result {
//         Ok(f) => f,
//         Err(e) => return Err(e), // Early return the error to the caller
//     };
//
//     let mut contents = String::new();
//     match file.read_to_string(&mut contents) {
//         Ok(_) => Ok(contents),
//         Err(e) => Err(e),
//     }
// }
//
// // 2. The IDIOMATIC WAY (Using `?`)
// // This function does the Exact same thing as the one above
// fn read_file_idiomatic() -> Result<String, io::Error> {
//     let mut contents = String::new();
//
//     // The `?` unwraps the file if it exists, or early-returns the error if it doesn't!
//     let mut file = File::open("config.txt")?;
//     file.read_to_string(&mut contents)?;
//
//     Ok(contents)
// }

// 3. THE CHAINED WAY (Ultimate Rust)
fn read_file_chained() -> Result<String, io::Error> {
    let mut contents = String::new();
    // We can chain methods directly on the unwrapped `?` values!
    File::open("config.txt")?.read_to_string(&mut contents)?;
    Ok(contents)
}

fn main() {
    // Because we propagated the error, `main` now decides how to handle it.
    match read_file_chained() {
        Ok(text) => println!("File contents: {}", text),
        Err(e) => println!("Main handled the error: {}", e),
    }
}
