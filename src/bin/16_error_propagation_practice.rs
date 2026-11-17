// PRACTICE TEST: Propagate errors using the `?` operator.

use std::fs::File;
use std::io::{self, Read};

// Task 1: Refactor this function.
// Delete the `match` blocks and replace them with the `?` operator.
fn get_username_from_file() -> Result<String, io::Error> {
    // let file_result = File::open("username.txt");

    // <--- FIX THIS: Replace this match block with `?`
    // let mut file = match file_result {
    //     Ok(f) => f,
    //     Err(e) => return Err(e),
    // };
    // let mut file = File::open("username.txt")?;

    let mut username = String::new();
    // <--- FIX THIS: Replace this match block with `?`
    // match file.read_to_string(&mut username) {
    //     Ok(_) => Ok(username),
    //     Err(e) => Err(e),
    // }
    // file.read_to_string(&mut username)?;

    File::open("username.txt")?.read_to_string(&mut username)?;
    Ok(username)
}

fn main() {
    // We attempt to call the function and handle the returned Result here.
    match get_username_from_file() {
        Ok(name) => println!("Found username: {}", name),
        Err(e) => println!("Could not find username: {}", e),
    }
}
