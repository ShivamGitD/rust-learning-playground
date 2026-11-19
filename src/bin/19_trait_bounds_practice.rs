// PRACTICE TEST: Multiple Trait Bounds (+), Same-Type Bounds, and `where` Clauses.

use std::fmt::{Debug, Display};

trait Describable {
    fn describe(&self) -> String;
}

#[derive(Debug)]
struct Server {
    name: String,
    port: u16,
}

impl Describable for Server {
    fn describe(&self) -> String {
        format!("Server '{}' on port {}", self.name, self.port)
    }
}

// Task 1: Multiple Trait Bounds with `+`
// Currently, this function fails to compile because `T` only implements `Describable`,
// not `Debug` (which is required for `{:?}`).
// <--- FIX THIS: Add `+ Debug` to the trait bound on `T`.
fn log_item<T: Describable + Debug>(item: &T) {
    println!("Summary: {} | Raw: {:?}", item.describe(), item);
}

// Task 2: Same-Type Trait Bound
// Write a function `print_pair` that takes two references (`first` and `second`)
// of the EXACT SAME generic type `T`, where `T` implements `Describable`.
// Print both descriptions on one line.
// <--- FIX THIS: Define `print_pair<T: Describable>(first: &T, second: &T)`
fn print_pair<T: Describable>(first: &T, second: &T) {
    println!(
        "first: {} | second: {}",
        first.describe(),
        second.describe()
    );
}

// Task 3: Refactor to a `where` Clause
// This signature works, but it is cluttered and hard to read.
// <--- FIX THIS: Move the trait bounds into a `where` clause below the function signature.
fn detailed_report<T, U>(title: &T, item: &U)
where
    T: Display + Debug,
    U: Describable + Debug,
{
    println!("[{}] {} (debug: {:?})", title, item.describe(), item);
}

fn main() {
    let srv1 = Server {
        name: String::from("Auth-API"),
        port: 8080,
    };
    let srv2 = Server {
        name: String::from("Billing-API"),
        port: 8081,
    };

    log_item(&srv1);

    // Uncomment once Task 2 is complete:
    print_pair(&srv1, &srv2);

    let report_title = String::from("Health Check");
    detailed_report(&report_title, &srv1);
}
