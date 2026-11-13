---
id: REF-01
aliases: ["References", "Borrowing", "Mutable References"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-13
physical_diagram: "Yes - REF-01"
---

# [[References and Borrowing]]

## 🧠 Synthesized Summary
A **Reference** is like a pointer that follows an address to access data owned by another variable. The act of creating a reference is called **Borrowing**. Because references do not take ownership, the underlying data is not dropped when the reference goes out of scope. By default, references are immutable (`&T`). You can create a mutable reference (`&mut T`) to modify borrowed data, but Rust enforces strict rules to prevent data races: you can have *either* one mutable reference *or* any number of immutable references in a specific scope, but never both at the same time.

## 💡 Active Recall
> [!question]- What is the difference between Ownership and Borrowing?
> Ownership (`String`) means the variable controls the memory and drops it when it goes out of scope. Borrowing (`&String`) means the variable only gets to view or borrow the data temporarily; it does not drop the data when it finishes.

> [!question]- What happens if you try to modify data through a standard reference (`&s`)?
> The compiler will throw an error. Just like variables are immutable by default, references are also immutable. You must explicitly create a mutable reference (`&mut s`) to modify borrowed data.

> [!question]- What is Rust's strict rule regarding mutable references to prevent Data Races?
> In any given scope, you can have exactly *one* mutable reference to a piece of data. Furthermore, you cannot have a mutable reference while *any* immutable references to that same data currently exist.

## 🗺️ Visual Anchor
**Diagram ID:** `REF-01`
*Reference this Mermaid diagram to draw your physical Memory Map showing a Borrow:*

```mermaid
flowchart LR
    subgraph Stack["Stack Memory"]
        direction TB
        S1["s1 (Owner) <br> ptr, len, capacity"]
        S2["s2 (Borrower) <br> ptr to s1"]
    end
    subgraph Heap["Heap Memory"]
        direction TB
        Data["Value: 'hello'"]
    end
    
    S1 -->|Owns & Frees| Data
    S2 -.->|Borrows| S1
    
    style S1 stroke:#6f6,stroke-width:2px
    style S2 stroke:#f96,stroke-dasharray: 5 5
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[REF-01]]
// Demonstrating immutable and mutable borrowing.

fn main() {
    let mut s1 = String::from("hello");
    
    // 1. Immutable Borrowing (Multiple allowed)
    let r1 = &s1;
    let r2 = &s1;
    println!("Immutable borrows: {} and {}", r1, r2);
    // r1 and r2's scopes end here because they are not used again.
    
    // 2. Mutable Borrowing (Only one allowed, and only after immutables are done)
    let r3 = &mut s1;
    r3.push_str(", world!");
    println!("Mutable borrow updated string: {}", r3);
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "06_references_explain"
```