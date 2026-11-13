---
id: DTY-01
aliases: ["Data Types", "Scalar Types", "Compound Types", "Tuples", "Arrays"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-13
physical_diagram: "Yes - DTY-01"
---

# [[Data Types]]

## 🧠 Synthesized Summary
Rust is a statically typed language, meaning the compiler must know the data type of all variables at compile time. Types are divided into [[Scalar Types]] (single values like integers, floats, booleans, and 4-byte Unicode characters) and [[Compound Types]] (groupings of values). The two primary compound types are [[Tuples]] (fixed-length collections of mixed types) and [[Arrays]] (fixed-length collections of a single type, stored entirely on the stack).

## 💡 Active Recall
> [!question]- What is the primary difference between a Tuple and an Array in Rust?
> Both have a fixed length that cannot grow or shrink. However, a Tuple can contain mixed data types (e.g., an `i32` and a `f64`), while an Array must contain elements of the exact same data type.

> [!question]- How does Rust handle accessing an array index that is out of bounds?
> Unlike C or C++, which might silently allow invalid memory access, Rust performs runtime bounds checking. If you try to access an index past the end of an array, the program will instantly panic and exit to guarantee memory safety.

> [!question]- How much memory does a `char` take up in Rust, and why?
> A `char` in Rust takes up 4 bytes. It represents a Unicode Scalar Value, meaning it can store much more than standard ASCII, including accented letters and emojis.

## 🗺️ Visual Anchor
**Diagram ID:** `DTY-01`
*Reference this Mermaid diagram to draw your physical Memory Map showing compound types on the stack:*

```mermaid
flowchart LR
    subgraph Stack["Stack Memory"]
        direction TB
        subgraph Array["Array: [i32; 3]"]
            direction TB
            A1[Index 0: 10]
            A2[Index 1: 20]
            A3[Index 2: 30]
        end
        subgraph Tuple["Tuple: (i32, f64, char)"]
            direction TB
            T0[Index 0: 500]
            T1[Index 1: 6.4]
            T2[Index 2: '😻']
        end
    end
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[DTY-01]]
// Demonstrating Rust's Scalar and Compound data types.

fn main() {
    // SCALAR
    let cat_emoji: char = '😻'; 

    // COMPOUND: Tuple (Mixed types)
    let person: (&str, i32, f64) = ("Shivam", 24, 5.9);
    let (name, age, height) = person; // Destructuring
    
    // COMPOUND: Array (Same types, fixed length)
    let months: [&str; 3] = ["Jan", "Feb", "Mar"];
    let first_month = months[0]; // Indexing
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "02_data_types_explain"
```