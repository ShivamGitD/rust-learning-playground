//! # Error Handling (Chapter 9)

use std::fs::File;

fn main() {
    println!("--- Error Handling Explanation ---");

    // ================================================================
    // 1. UNRECOVERABLE ERRORS (panic!)
    // ================================================================
    // Uncommenting the line below will instantly crash the program.
    // panic!("Something went terribly wrong!");

    // ================================================================
    // 2. RECOVERABLE ERRORS (Result Enum)
    // ================================================================
    // File::open returns a Result<std::fs::File, std::io::Error>
    // It does NOT just return the file!
    let file_result = File::open("does_not_exist.txt");

    // We MUST use a match block to handle both possibilities.
    let _file = match file_result {
        Ok(file) => {
            println!("Success! The file was opened.");
            file // Return the file to bind to the `_file` variable
        }
        Err(error) => {
            println!("Graceful failure: {:?}", error);
            // We can't return a file here, so we might return early or create a default.
            // For this example, we just break out of the function safely.
            return;
        }
    };

    // ================================================================
    // 3. SHORTCUTS: unwrap() and expect()
    // ================================================================
    // If you are writing a quick script and WANT the program to crash if the file is missing,
    // you can use .unwrap() or .expect().

    // .unwrap() panics with a generic, ugly message.
    // let _f1 = File::open("missing.txt").unwrap();

    // .expect() panics with your custom, helpful message. (This is highly preferred!)
    // let _f2 = File::open("missing.txt").expect("Critical: config.txt is missing!");
}
