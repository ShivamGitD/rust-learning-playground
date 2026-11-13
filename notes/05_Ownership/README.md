---
id: OWN-01
aliases: ["Ownership", "Move Semantics", "Copy Trait", "Drop"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-13
physical_diagram: "Yes - OWN-01"
---

# [[Ownership]]

## 🧠 Synthesized Summary
Ownership is Rust's central feature for guaranteeing memory safety without a garbage collector. Memory on the heap is managed through a system of strict rules: 1. Each value has a variable called its *owner*. 2. There can only be *one* owner at a time. 3. When the owner goes out of scope, the value is automatically dropped (freed). Because there can only be one owner, assigning a heap-allocated variable to another (e.g., `let s2 = s1;`) *moves* the ownership, completely invalidating the original variable to prevent double-free errors.

## 💡 Active Recall
> [!question]- What are the three strict rules of Ownership in Rust?
> 1. Each value in Rust has an owner. 
> 2. There can only be one owner at a time. 
> 3. When the owner goes out of scope, the value will be dropped.

> [!question]- What happens when you assign one `String` variable to another (`let s2 = s1;`), and why?
> Rust performs a "Move". The ownership of the heap data is transferred to `s2`, and `s1` is instantly invalidated. If you try to use `s1` afterward, the compiler will throw an error. This prevents two variables from trying to free the same memory when they go out of scope (a double-free error).

> [!question]- Why does `let x = 5; let y = x;` work without invalidating `x`, but doing the same with a `String` fails?
> Integers (`i32`) have a known, fixed size and are stored entirely on the Stack. They implement the `Copy` trait, meaning their actual value is cheaply copied. `String` data is stored on the Heap, so it implements "Move" semantics instead to avoid expensive deep copies.

## 🗺️ Visual Anchor
**Diagram ID:** `OWN-01`
*Reference this Mermaid diagram to draw your physical Memory Map showing a "Move":*

```mermaid
flowchart LR
    subgraph Stack["Stack Memory"]
        direction TB
        S1["s1 (Moved / Invalidated)"]
        S2["s2 (Valid Owner)"]
    end
    subgraph Heap["Heap Memory"]
        direction TB
        Data["Value: 'hello'"]
    end
    
    S1 -.->|Transfers Ownership| S2
    S2 -->|Points to & Controls| Data
    
    style S1 stroke:#f66,stroke-dasharray: 5 5
    style S2 stroke:#6f6,stroke-width:2px
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[OWN-01]]
// Demonstrating the difference between Copy (Stack) and Move (Heap).

fn main() {
    // --- STACK DATA (Copy Trait) ---
    let x = 5;
    let y = x; // x is copied to y. Both are valid.
    println!("x = {}, y = {}", x, y);

    // --- HEAP DATA (Move Semantics) ---
    let s1 = String::from("hello");
    let s2 = s1; // Ownership moves to s2. s1 is now INVALID.
    
    // println!("s1 = {}", s1); // <--- COMPILER ERROR! Value borrowed here after move.
    println!("s2 = {}", s2);
    
    // To actually duplicate heap data, you must explicitly use .clone()
    let s3 = s2.clone();
    println!("s2 = {}, s3 = {}", s2, s3);
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
# ... other package settings ...
default-run = "05_ownership_explain"
```