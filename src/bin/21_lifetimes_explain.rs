//! # Validating References with Lifetimes (Chapter 10.3)

// 1. LIFETIMES IN FUNCTIONS
// Without `'a`, Rust doesn't know if the returned `&str` borrows from `x` or `y`.
// By annotating both inputs and the output with `'a`, we tell Rust:
// "The returned reference will live as long as the SHORTER of `x` and `y`."
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// 2. LIFETIMES IN STRUCTS
// If a struct stores a reference, it MUST declare a lifetime parameter.
// This guarantees an `ImportantExcerpt` cannot outlive the `part` it points to.
struct ImportantExcerpt<'a> {
    part: &'a str,
}

// 3. LIFETIMES IN METHODS
// Notice `<'a>` right after `impl`, just like generic types `<T>`.
impl<'a> ImportantExcerpt<'a> {
    // Lifetime Elision Rule: Because `&self` is a parameter, Rust automatically
    // assigns `&self`'s lifetime to the returned `&str`—no explicit `'a` needed here!
    fn get_part(&self) -> &str {
        self.part
    }
}

// 4. THE `'static` LIFETIME
// String literals are baked into the program binary, so they live forever.
fn get_greeting() -> &'static str {
    "Hello from static memory!"
}

fn main() {
    println!("--- Function Lifetimes ---");
    let string1 = String::from("abcd");
    let string2 = "xyz";
    let result = longest(string1.as_str(), string2);
    println!("The longest string is: {}", result);

    println!("\n--- Struct & Method Lifetimes ---");
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    println!("Excerpt: {}", excerpt.get_part());

    println!("\n--- Static Lifetime ---");
    println!("{}", get_greeting());
}
