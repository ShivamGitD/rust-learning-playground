---
id: TEST-01
aliases: ["Automated Tests", "Unit Tests", "Integration Tests", "Cargo Test"]
tags: ["rust", "testing", "cargo", "concept", "status/learning"]
date: 2026-12-02
physical_diagram: "No"
---

# [[Writing Automated Tests]]

## 🧠 Synthesized Summary

Rust has first-class testing built directly into `cargo test`. Tests verify that your code behaves as expected using assertion macros (`assert!`, `assert_eq!`, `assert_ne!`), panic checks (`#[should_panic]`), or `Result<T, E>` return types.

Tests are split into two categories:
1. **Unit Tests:** Live inside the same file as your code under `#[cfg(test)] mod tests`. Because they are a child module, they **can test private functions**.
2. **Integration Tests:** Live in a top-level `tests/` directory. Cargo compiles each file there as a separate external crate, so they can **only test your `pub` API**.

## 💡 Active Recall

> [!question]- Why do we put `#[cfg(test)]` on `mod tests`?
> It tells the compiler to only compile and include the test module when running `cargo test`, keeping test code out of your final release binary.

> [!question]- How do you verify that a function panics with a specific error message?
> Annotate the test with `#[should_panic(expected = "substring of panic message")]`.

> [!question]- When would you make a test function return `Result<(), String>`?
> When you want to use the `?` operator inside the test body instead of calling `.unwrap()`. (Note: you cannot combine `#[should_panic]` with a `Result`-returning test.)

> [!question]- How do you see `println!` output from passing tests when running `cargo test`?
> Run `cargo test -- --nocapture`.

## 💻 Implementation & Proof

```rust
fn add_two(a: i32) -> i32 {
    a + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_two() {
        assert_eq!(add_two(2), 4, "Expected 2 + 2 to equal 4");
    }

    #[test]
    fn test_with_result() -> Result<(), String> {
        if add_two(2) == 4 {
            Ok(())
        } else {
            Err(String::from("2 + 2 did not equal 4"))
        }
    }

    #[test]
    #[should_panic(expected = "cannot divide by zero")]
    fn test_panic() {
        panic!("cannot divide by zero");
    }
}
```

## ⚙️ Bacon & Cargo Config

To run this practice file's tests directly:

```bash
cargo test --bin 22_testing_practice
```

Or to run them with `bacon`:

```bash
bacon test
```