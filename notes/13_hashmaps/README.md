---
id: HASH-01
aliases: ["Hash Maps", "HashMap<K, V>", "Dictionaries"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-16
physical_diagram: "Yes - HASH-01"
---

# [[Hash Maps]]

## 🧠 Synthesized Summary
A `HashMap<K, V>` stores a mapping of keys of type `K` to values of type `V` using a hashing function. Unlike `Vec` and `String`, Hash Maps are not included in Rust's prelude, so you must explicitly bring them into scope with `use std::collections::HashMap;`. Data is stored on the heap. Hash Maps take ownership of owned values (like `String`) but copy types that implement the `Copy` trait (like `i32`).

## 💡 Active Recall

> [!question]- Do you need to import Hash Maps?
> Yes. Unlike `String` and `Vec`, you must bring it into scope: `use std::collections::HashMap;`.

> [!question]- What happens to a `String` when you insert it as a key or value into a Hash Map?
> The Hash Map takes ownership of it. The original `String` variable is moved and can no longer be used.

> [!question]- What does `map.get(&key)` return, and why?
> It returns an `Option<&V>`. It returns an `Option` because the key might not exist, and it returns a reference (`&V`) so it doesn't take ownership of the value out of the map.

> [!question]- What is the most efficient way to insert a value ONLY if the key doesn't already exist?
> Use the `.entry()` API combined with `.or_insert()`: `map.entry(key).or_insert(value);`.

## 🗺️ Visual Anchor
**Diagram ID:** `HASH-01`
*Reference this Mermaid diagram to visualize how keys are mapped to values, and how the `entry` pattern routes data:*

```mermaid
flowchart LR
    subgraph Keys["Keys (Type K)"]
        direction TB
        k1["String::from('Blue')"]
        k2["String::from('Yellow')"]
    end
    subgraph Values["Values (Type V)"]
        direction TB
        v1["10"]
        v2["50"]
    end
    k1 -- Hashed --> v1
    k2 -- Hashed --> v2
```

## 💻 Implementation & Proof

```rust
// ANCHOR: [[HASH-01]]
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    // 1. Insertion
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // 2. Safe Retrieval
    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);
    
    // 3. Conditional Insertion (Only if key doesn't exist)
    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Red")).or_insert(30);

    // 4. Updating based on old value
    let text = "hello world wonderful world";
    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1; // Dereference to mutate the value
    }
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "13_hashmaps_explain"
```