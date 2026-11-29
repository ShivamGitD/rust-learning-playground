// PRACTICE TEST: Fix missing lifetime annotations in functions and structs.

// Task 1: Add the `'a` lifetime annotation to this function signature
// so it compiles. Both `a`, `b`, and the return type should share `'a`.
// <--- FIX THIS: Add `<'a>` and `&'a str` annotations
fn shortest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() < b.len() { a } else { b }
}

// Task 2: This struct holds a string slice reference, so it currently fails to compile.
// <--- FIX THIS: Add a lifetime parameter `'a` to `LogEntry` and its `message` field.
struct LogEntry<'a> {
    level: u8,
    message: &'a str,
}

// Task 3: Implement a method `summary(&self) -> String` on `LogEntry`
// that returns a formatted string like: "[Level 1] Server started"
// (Remember to put `<'a>` after `impl` and on `LogEntry<'a>`!)
// <--- FIX THIS: Write `impl<'a> LogEntry<'a>` with `fn summary(&self) -> String`
impl<'a> LogEntry<'a> {
    fn summary(&self) -> String {
        format!("[Level {}] {}", self.level, self.message)
    }
}

fn main() {
    let s1 = String::from("Rust");
    let s2 = String::from("TypeScript");
    println!("Shortest: {}", shortest(&s1, &s2));

    let msg = String::from("Server started");
    let entry = LogEntry {
        level: 1,
        message: &msg,
    };

    // Once Task 3 is complete, uncomment the line below:
    println!("{}", entry.summary());
}
