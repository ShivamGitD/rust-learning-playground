---
id: ERR-01
aliases: ["Error Handling", "panic!", "Result<T, E>", "unwrap", "expect"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-17
physical_diagram: "Yes - ERR-01"
---

# [[Error Handling]]

## 🧠 Synthesized Summary

Rust groups errors into two major categories:

1. **Unrecoverable Errors:** These are catastrophic failures where the program has no way to continue (e.g., accessing an array out of bounds). Rust uses the `panic!` macro to immediately stop execution and clean up memory.

2. **Recoverable Errors:** These are expected problems that the program can handle (e.g., a file not found, or a bad network connection). Rust uses the `Result<T, E>` enum, which forces the developer to explicitly handle the `Ok` (Success) and `Err` (Failure) cases at compile time.

## 💡 Active Recall

> [!question]- What is the difference between `unwrap()` and `expect()`?
> Both are convenience methods called on a `Result`. If the Result is `Ok`, they return the inner value. If the Result is `Err`, they both `panic!`. The only difference is that `expect("message")` lets you provide a custom error message for the panic, making debugging much easier.

> [!question]- Why doesn't Rust have `try/catch` exceptions?
> Exceptions hide control flow. By returning a `Result` enum, Rust makes error handling a visible, strictly typed part of the function signature. The compiler will literally refuse to compile the program if you ignore the `Err` variant.

## 🗺️ Visual Anchor

**Diagram ID:** `ERR-01`
*Reference this Mermaid diagram to visualize the Rust error handling decision tree:*

```mermaid
flowchart TD
    Error["Something went wrong!"]
    Error --> Recoverable["Recoverable? (e.g., File missing)"]
    Error --> Unrecoverable["Unrecoverable? (e.g., Corrupted state)"]
    
    Recoverable --> ResultEnum["Result<T, E>"]
    ResultEnum --> Ok["Ok(T)"]
    ResultEnum --> Err["Err(E)"]
    
    Unrecoverable --> PanicMacro["panic! macro"]
    PanicMacro --> Crash["Program safely crashes"]
    
    Err -.->|Using unwrap/expect| PanicMacro
```

## 💻 Implementation & Proof

```rust
// ANCHOR: [[ERR-01]]
use std::fs::File;

fn main() {
    // 1. Unrecoverable (Crash immediately)
    // panic!("Crash and burn");

    // 2. Recoverable (Handle safely with match)
    let file_result = File::open("hello.txt");
    match file_result {
        Ok(file) => println!("File opened successfully: {:?}", file),
        Err(error) => println!("Failed to open file: {}", error),
    };

    // 3. Recoverable -> Unrecoverable (Shortcuts)
    // let file = File::open("missing.txt").unwrap();
    // let file = File::open("missing.txt").expect("Could not find the configuration file!");
}
```

## ⚙️ Bacon & Cargo Config

To run this specific file with `bacon`, update your `Cargo.toml`:

```toml
[package]
default-run = "15_error_handling_explain"
```