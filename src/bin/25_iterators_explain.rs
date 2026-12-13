//! # Iterators & Refactoring minigrep (Chapter 13.2 & 13.3)

use std::env;

// 1. THE THREE ITERATION MODES
fn demo_iteration_modes() {
    let mut nums = vec![10, 20, 30];

    // A. `.iter()` -> yields `&i32` (collection remains usable afterward)
    let sum: i32 = nums.iter().sum();
    println!("Sum via .iter(): {}", sum);

    // B. `.iter_mut()` -> yields `&mut i32` (modifies items in place)
    for val in nums.iter_mut() {
        *val += 5;
    }
    println!("After .iter_mut(): {:?}", nums);

    // C. `.into_iter()` -> yields owned `i32` (`nums` is moved and cannot be used again)
    let doubled: Vec<i32> = nums.into_iter().map(|x| x * 2).collect();
    println!("Consumed via .into_iter(): {:?}", doubled);
}

// 2. ITERATOR ADAPTORS (LAZY) VS CONSUMING ADAPTORS
fn demo_adaptors() {
    let words = ["rust", "is", "fast", "and", "safe"];

    // `filter` and `map` are lazy adaptors; `.collect()` is the consuming adaptor.
    let shouting_long_words: Vec<String> = words
        .iter()
        .filter(|word| word.len() >= 4) // keeps &"rust", &"fast", &"safe"
        .map(|word| word.to_uppercase()) // converts each &str to owned String
        .collect();

    println!("Filtered & mapped: {:?}", shouting_long_words);
}

// 3. CUSTOM ITERATOR IMPLEMENTATION
struct Counter {
    count: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Counter {
        Counter { count: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

// 4. REFACTORED `minigrep` (ZERO `.clone()`, DECLARATIVE `search`)
pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    // Accepts any iterator yielding `String` (like `env::args()` or `vec![...].into_iter()`)
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next(); // Skip the program name (`args[0]`)

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

fn main() {
    println!("--- 1. Iteration Modes ---");
    demo_iteration_modes();

    println!("\n--- 2. Adaptors ---");
    demo_adaptors();

    println!("\n--- 3. Custom Iterator ---");
    let custom_sum: u32 = Counter::new(5).filter(|x| x % 2 == 1).sum();
    println!("Sum of odd numbers up to 5: {}", custom_sum);

    println!("\n--- 4. Refactored minigrep Config & Search ---");
    let fake_args = vec![
        String::from("minigrep"),
        String::from("fast"),
        String::from("poem.txt"),
    ];
    let cfg = Config::build(fake_args.into_iter()).unwrap();
    let sample = "Rust:\nsafe, fast, productive.\nPick three.";
    println!(
        "Matches for '{}': {:?}",
        cfg.query,
        search(&cfg.query, sample)
    );
}
