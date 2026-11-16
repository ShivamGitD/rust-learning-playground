---
id: HASH-02
aliases: ["HashMap Iteration", "SipHash", "Hashing Algorithms"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-16
physical_diagram: "No"
---

# [[Advanced Hash Maps]]

## 🧠 Synthesized Summary

By default, Rust's `HashMap` uses a hashing algorithm called **SipHash**. This algorithm is cryptographically secure and designed specifically to prevent HashDoS (Denial of Service) attacks, where an attacker feeds a server specific keys that all hash to the same memory slot, grinding the server to a halt.

Because of this security feature, two things are true:
1. **Random Iteration:** Iterating over a `HashMap` yields keys in a completely random order that changes every single time you run the program.
2. **Performance Trade-off:** SipHash is extremely secure but slightly slower than hashing algorithms used in some other languages. 

## 💡 Active Recall

> [!question]- Why do the elements of a HashMap print in a different order every time you run the program?
> Rust seeds its SipHash algorithm randomly on every execution. This randomizes how keys map to memory, preventing attackers from predicting the hash layout.

> [!question]- How do you fix the performance drop if you don't need cryptographic security (e.g., in a local video game)?
> You can swap the default hasher by bringing in an external crate like `ahash` or `rustc-hash`, which provide blazingly fast, non-cryptographic hashing algorithms.

## 💻 Implementation & Proof

```rust
use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert(1, "A");
    map.insert(2, "B");
    map.insert(3, "C");

    // The order printed here will be unpredictable!
    for (key, value) in &map {
        println!("{}: {}", key, value);
    }
}
```

## ⚙️ Bacon & Cargo Config

To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "14_hashmaps_advanced_experiment"
```