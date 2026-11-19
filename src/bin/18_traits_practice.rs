// PRACTICE TEST: Define a Trait, implement it for two structs, and use it as a parameter.

// Task 1: Define a trait named `Describable` with one method:
// `fn describe(&self) -> String;`
// <--- FIX THIS: Define the `Describable` trait here
pub trait Describable {
    fn describe(&self) -> String;
}

struct Server {
    name: String,
    port: u16,
}

struct Database {
    engine: String,
}

// Task 2: Implement `Describable` for `Server`.
// Return a String like: "Server 'API' running on port 8080"
// <--- FIX THIS: Implement `Describable` for `Server`
impl Describable for Server {
    fn describe(&self) -> String {
        format!("Server '{}' running on port {}", self.name, self.port)
    }
}

// Task 3: Implement `Describable
// ` for `Database`.
// Return a String like: "Database engine: SQLite"
// <--- FIX THIS: Implement `Describable` for `Database`
impl Describable for Database {
    fn describe(&self) -> String {
        format!("Database engine: {}", self.engine)
    }
}

// Task 4: Write a function named `print_info` that takes a reference to ANY type
// implementing `Describable` (`item: &impl Describable`) and prints its description.
// <--- FIX THIS: Define `print_info` here
fn print_info(item: &impl Describable) {
    println!("item: {}", item.describe());
}

fn main() {
    let srv = Server {
        name: String::from("API"),
        port: 8080,
    };

    let db = Database {
        engine: String::from("SQLite"),
    };

    // Once Tasks 1-4 are complete, uncomment these two lines:
    print_info(&srv);
    print_info(&db);
}
