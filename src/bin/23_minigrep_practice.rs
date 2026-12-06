// PRACTICE TEST: Build the core `minigrep` components and verify with unit tests + CLI args.
// Test with: cargo test --bin 23_minigrep_practice
// Run with:  cargo run --bin 23_minigrep_practice -- name Cargo.toml

use std::env;
use std::error::Error;
use std::fs;
use std::process;

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    // Task 1: Implement `Config::build(args: &[String]) -> Result<Config, &'static str>`.
    // - If `args.len() < 3`, return `Err("not enough arguments")`.
    // - Extract `query` (`args[1]`) and `file_path` (`args[2]`).
    // - Check `ignore_case` using `env::var("IGNORE_CASE").is_ok()`.
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments. Usage: <query> <file_path>");
        }

        // Chapter 13 will eliminate these `.clone()` calls using iterators.
        let query = args[1].clone();
        let file_path = args[2].clone();
        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

// Task 2: Implement `run(config: Config) -> Result<(), Box<dyn Error>>`.
// - Read `config.file_path` into a `String` using `fs::read_to_string(...)` and `?`.
// - Call `search_case_insensitive` if `config.ignore_case` is true, otherwise `search`.
// - Print each matching line with `println!("{line}");` and return `Ok(())`.
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}

// Task 3: Add the proper `'a` lifetime annotations to `search` so the returned
// vector of string slices borrows from `contents`, then implement line matching
// using `contents.lines()` and `line.contains(query)`.
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

// Task 4: Add `'a` lifetime annotations and implement case-insensitive search.
// Hint: Convert `query` with `.to_lowercase()`, then check `line.to_lowercase().contains(&query)`.
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase(); // Returns an owned `String`
    let mut results = Vec::new();

    for line in contents.lines() {
        // `to_lowercase()` creates a new `String`, so we pass `&query` (`&String` -> `&str`)
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }

    results
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_build_fails_when_args_missing() {
        let args = vec![String::from("minigrep"), String::from("only_one_arg")];
        assert!(Config::build(&args).is_err());
    }

    #[test]
    fn test_config_build_succeeds() {
        let args = vec![
            String::from("minigrep"),
            String::from("hello"),
            String::from("Cargo.toml"),
        ];
        let config = Config::build(&args).expect("Should build valid Config");
        assert_eq!(config.query, "hello");
        assert_eq!(config.file_path, "Cargo.toml");
    }

    #[test]
    fn test_case_sensitive_search() {
        let query = "fast";
        let contents = "Rust:\nsafe, fast, productive.\nFast lane.";
        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn test_case_insensitive_search() {
        let query = "FAST";
        let contents = "Rust:\nsafe, fast, productive.\nFast lane.";
        assert_eq!(
            vec!["safe, fast, productive.", "Fast lane."],
            search_case_insensitive(query, contents)
        );
    }
}
