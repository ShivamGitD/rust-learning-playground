---
id: ERR-02
aliases: ["Error Propagation", "? Operator"]
tags: ["rust", "error-handling", "question-mark", "status/learning"]
date: 2026-11-17
physical_diagram: "No"
---

# [[Error Propagation]]

## 🧠 Synthesized Summary

When you are writing a helper function (like reading a file or making a network request), you usually don't want to handle the error inside that function. Instead, you want to return the error to the calling function so the caller can decide what to do.

This is called **propagating** the error.

While you can do this by returning `Err(e)` inside a `match` block, Rust provides the `?` operator as a dedicated, hyper-concise shortcut for this exact pattern.

## 💡 Active Recall

> [!question]- What does the `?` operator do?
> Placed after a `Result` value, it does one of two things:
>
> 1. If the value is `Ok`, it unwraps the inner value and continues the code.
> 2. If the value is `Err`, it **immediately returns** from the whole function and passes that `Err` back to the caller.

> [!warning] The Golden Rule of `?`
> You can **only** use the `?` operator inside a function that returns a `Result` or an `Option`. If you try to use `?` in a standard `main` function that returns `()` (nothing), the compiler will throw an error.

## 💻 Implementation & Proof

```rust
use std::fs::File;
use std::io::{self, Read};

// Notice the return type: Result<String, io::Error>
fn read_file_idiomatic() -> Result<String, io::Error> {
    let mut contents = String::new();
    
    // The `?` unwraps the file if it exists, or early-returns the error if it doesn't!
    let mut file = File::open("config.txt")?; 
    file.read_to_string(&mut contents)?;
    
    Ok(contents)
}
```

## ⚙️ Bacon & Cargo Config

To run the practice file with `bacon`, update your `Cargo.toml`:

```toml
[package]
default-run = "16_error_propagation_practice"
```