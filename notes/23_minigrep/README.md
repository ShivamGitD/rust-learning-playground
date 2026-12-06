---
id: CLI-01
aliases: ["minigrep", "CLI Program", "Environment Variables", "Box<dyn Error>"]
tags: ["rust", "cli", "project", "error-handling", "status/learning"]
date: 2026-12-06
physical_diagram: "No"
---

# [[Building a Command Line Program (minigrep)]]

## 🧠 Synthesized Summary

Chapter 12 ties together ownership, lifetimes, error handling, and automated tests into a real command-line search tool (`minigrep`). 

The core architectural lesson is **separation of concerns**: keep `main.rs` thin (handling only CLI argument collection and `process::exit(1)`) while moving configuration parsing, file I/O, and search logic into a testable library structure (`lib.rs`).

## 💡 Active Recall

> [!question]- Why use `Config::build` instead of `Config::new`?
> By Rust convention, `new` is expected never to fail. Fallible constructors return a `Result` and are named `build`.

> [!question]- What does `Result<(), Box<dyn std::error::Error>>` allow `run()` to do?
> `Box<dyn Error>` is a trait object representing *any* type that implements the standard `Error` trait. This lets `run()` propagate different concrete error types (such as `std::io::Error`) with `?` without defining a custom error enum.

> [!question]- Why print error messages with `eprintln!` instead of `println!`?
> `eprintln!` writes to standard error (`stderr`), whereas `println!` writes to standard output (`stdout`). If a user redirects output to a file (`cargo run -- query file.txt > out.txt`), `stderr` messages still appear on the terminal instead of being hidden inside `out.txt`.

> [!question]- Why does `search<'a>(query: &str, contents: &'a str) -> Vec<&'a str>` only attach `'a` to `contents`?
> Because the returned line slices point directly to text inside `contents` (the file buffer), not `query`. `query` gets its own independent elided lifetime.

## 💻 Implementation & Proof

```rust
use std::env;
use std::error::Error;
use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }
        Ok(Config {
            query: args[1].clone(),
            file_path: args[2].clone(),
            ignore_case: env::var("IGNORE_CASE").is_ok(),
        })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.file_path)?;
    for line in search(&config.query, &contents) {
        println!("{line}");
    }
    Ok(())
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }
    results
}
```

## ⚙️ Bacon & Cargo Config

Run unit tests for the practice file:

```bash
cargo test --bin 23_minigrep_practice
```

Run the CLI binary with arguments and environment variables:

```bash
cargo run --bin 23_minigrep_practice -- name Cargo.toml
IGNORE_CASE=1 cargo run --bin 23_minigrep_practice -- EDITION Cargo.toml
```