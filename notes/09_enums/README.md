---
id: ENU-01
aliases: ["Enums", "Pattern Matching", "Option Enum", "Match Operator"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-13
physical_diagram: "Yes - ENU-01"
---

# [[Enums and Pattern Matching]]

## 🧠 Synthesized Summary
An **Enum** (enumeration) allows you to define a type by enumerating its possible variants. Unlike structs, enum variants can hold different types and amounts of data, or no data at all. Rust's `match` control flow operator is used to compare a value against a series of enum patterns and execute code based on which pattern matches. The compiler enforces **exhaustive matching**, meaning you must explicitly handle every possible variant. Rust doesn't have "null"; instead, it uses the built-in `Option<T>` enum (with variants `Some(T)` and `None`) to safely handle the concept of a missing value.

## 💡 Active Recall
> [!question]- Why is Rust's `Option<T>` enum safer than traditional "null" values in other languages?
> In languages with null, you can accidentally perform operations on a null pointer, causing runtime crashes. In Rust, an `Option<T>` is a distinct type from `T`. You physically cannot do math on an `Option<i32>`; the compiler forces you to use `match` to explicitly extract the `i32` or handle the `None` case, eliminating null pointer exceptions.

> [!question]- What does it mean that the `match` operator is "exhaustive"?
> It means the compiler guarantees that every single variant of the enum is handled in the match block. If you add a new variant to an enum later, your code will fail to compile until you update every `match` statement to handle the new case.

> [!question]- How does storing data in an Enum differ from storing data in a Struct?
> A struct requires all its fields to exist at once. An enum variant can hold a single piece of data (like a string), multiple pieces (like a tuple of integers), named fields (like an anonymous struct), or no data at all, but only ONE variant exists at any given time.

## 🗺️ Visual Anchor
**Diagram ID:** `ENU-01`
*Reference this Mermaid diagram to visualize how `Option` acts as a wrapper around data:*

```mermaid
flowchart TD
    subgraph Option Enum
        direction TB
        S["Variant: Some(T)"] -->|Contains| V("Actual Value (e.g., 5)")
        N["Variant: None"] -->|Contains| E("Empty / Nothing")
    end
    style S stroke:#6f6,stroke-width:2px
    style N stroke:#f66,stroke-width:2px
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[ENU-01]]
// Demonstrating Enums, Match, and the Option type.

enum Message {
    Quit,
    Write(String),
}

fn main() {
    // 1. Standard Enum Matching
    let msg = Message::Write(String::from("Hello"));
    match msg {
        Message::Quit => println!("Quitting..."),
        Message::Write(text) => println!("Message: {}", text),
    }

    // 2. Safe Null Handling with Option
    let some_number: Option<i32> = Some(5);
    let absent_number: Option<i32> = None;

    match some_number {
        Some(val) => println!("Safely extracted: {}", val),
        None => println!("No number present."),
    }
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "09_enums_explain"
```