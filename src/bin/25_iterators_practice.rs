// PRACTICE TEST: Iterator pipelines, custom `Iterator` trait, and zero-clone `minigrep` refactor.

fn main() {
    // Task 1: Using `.iter()`, `.filter()`, `.map()`, and `.collect()`,
    // take `scores`, keep only scores >= 50, add 5 bonus points to each,
    // and collect into a `Vec<i32>`.
    let scores = [35, 50, 72, 48, 90];
    let boosted_passing: Vec<i32> = scores
        .iter()
        .filter(|score| score >= &&50)
        .map(|score| score + 5)
        .collect(); // <--- FIX THIS

    println!("Boosted passing scores: {:?}", boosted_passing);
    assert_eq!(boosted_passing, vec![55, 77, 95]);

    // Task 2: Complete the `Countdown` custom iterator below so it counts down from `start` to `1`
    // (returning `Some(n)`), and returns `None` once it hits `0`.
    let countdown_vals: Vec<u32> = Countdown::new(4).collect();
    println!("Countdown: {:?}", countdown_vals);
    assert_eq!(countdown_vals, vec![4, 3, 2, 1]);

    // Task 3: Refactor `Config::build` below to take `mut args: impl Iterator<Item = String>`
    // and extract `query` and `file_path` using `args.next()` with zero `.clone()` calls!
    let cli_args = vec![
        String::from("minigrep"),
        String::from("Rust"),
        String::from("notes.md"),
    ];
    let config = Config::build(cli_args.into_iter()).expect("Valid args");
    assert_eq!(config.query, "Rust");
    assert_eq!(config.file_path, "notes.md");

    // Task 4: Refactor `search` below to use `.lines()`, `.filter(...)`, and `.collect()`.
    let text = "Hello world\nRust iterators are lazy\nRust is fast";
    assert_eq!(
        search("Rust", text),
        vec!["Rust iterators are lazy", "Rust is fast"]
    );
}

// <--- FIX THIS (Task 2): Implement `Iterator` for `Countdown`
struct Countdown {
    current: u32,
}

impl Countdown {
    fn new(start: u32) -> Self {
        Countdown { current: start }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current > 0 {
            let current = self.current;
            self.current -= 1;
            Some(current)
        } else {
            None
        }
    }
}

// <--- FIX THIS (Task 3): Implement `Config::build` using `args.next()`
struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Self, &'static str> {
        args.next(); // Skip the program name (`args[0]`)

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        Ok(Config { query, file_path })
    }
}

// <--- FIX THIS (Task 4): Implement `search` using iterator adaptors
fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}
