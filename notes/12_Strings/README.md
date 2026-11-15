---
id: STR-01
aliases: ["Strings", "String", "UTF-8"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-15
physical_diagram: "Yes - STR-01"
---

# [[Strings]]

## 🧠 Synthesized Summary

Rust has two main types of strings: the `String` type (owned, mutable, heap-allocated) and the string slice `&str` (borrowed, immutable, points to memory). Strings in Rust are guaranteed to be valid **UTF-8**, meaning characters can be 1 to 4 bytes long. Because of this variable length, Rust forbids direct indexing into strings (e.g., `s[0]`) to prevent reading invalid or partial character data.

## 💡 Active Recall

> [!question]- Why does `let s3 = s1 + &s2;` consume `s1` but leave `s2` alone?
> The `+` operator uses the `add` method, which takes ownership of `self` (the first string) and appends a slice of the second string to it. This is highly efficient because it avoids copying `s1`, but it means `s1` is no longer valid after the operation.

> [!question]- Why is the `format!` macro often preferred over the `+` operator?
> `format!` does not take ownership of any of its arguments. It allows you to build complex strings easily without worrying about borrow checker errors or destroying the original variables.

> [!question]- Why can't you use `my_string[0]` to get the first character?
> Because Strings are UTF-8 encoded. A single character (like a Hindi letter or an emoji) might take up multiple bytes. If you index by byte, you might get a broken piece of a character instead of a valid Unicode scalar value.

> [!question]- How do you safely iterate over the characters of a string?
> Use the `.chars()` method: `for c in my_string.chars() { ... }`.

## 🗺️ Visual Anchor

**Diagram ID:** `STR-01`
*Reference this Mermaid diagram to visualize why direct indexing is forbidden. A single character like the crab emoji takes up multiple bytes of index space:*

```mermaid
flowchart LR
    subgraph Bytes["Underlying Vec<u8> (Indices)"]
        direction LR
        b0["0"]
        b1["1"]
        b2["2"]
        b3["3"]
        b4["4"]
    end
    subgraph Chars["UTF-8 Characters"]
        direction LR
        h["H (1 byte)"]
        e["e (1 byte)"]
        crab["🦀 (4 bytes)"]
    end
    b0 --> h
    b1 --> e
    b2 --> crab
    b3 --> crab
    b4 -.-> crab
```

## 💻 Implementation & Proof

```rust
// ANCHOR: [[STR-01]]
fn main() {
    // 1. Creation and Updating
    let mut s = String::from("foo");
    s.push_str("bar");
    s.push('!');

    // 2. format! Macro (No ownership taken)
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let combined = format!("{}-{}", s1, s2);
    // s1 and s2 are still valid here!

    // 3. Iteration
    let emoji = "🚀Rust";
    for c in emoji.chars() {
        println!("{}", c); // Safely prints the rocket, then R, u, s, t
    }
}
```

## ⚙️ Bacon & Cargo Config

To run this specific file with `bacon`, update your `Cargo.toml`:

```toml
[package]
default-run = "12_strings_explain"
```