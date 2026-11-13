---
id: STR-01
aliases: ["Structs", "Custom Data Types", "Methods", "Associated Functions"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-13
physical_diagram: "Yes - STR-01"
---

# [[Structs]]

## 🧠 Synthesized Summary
A **Struct** (Structure) allows you to package multiple related values into a single custom data type. Unlike a tuple, each piece of data in a struct has a specific name (a field), meaning you don't have to rely on the order of the data to access it. You can attach behavior to structs using `impl` (implementation) blocks. Functions inside an `impl` block that take `&self` as their first parameter are called **Methods** (they act on a specific instance), while functions that don't take `self` are called **Associated Functions** (often used as constructors, like `String::from`).

## 💡 Active Recall
> [!question]- What is the key difference between a Tuple and a Struct?
> A Tuple uses ordered, unnamed data accessed by index (e.g., `tup.0`). A Struct uses unordered, named fields accessed by dot notation (e.g., `user.email`), making the code much more readable and self-documenting.

> [!question]- Can you make only a single field inside a struct mutable?
> No. Rust does not allow field-level mutability. To change any field, the entire instance of the struct must be declared as mutable (e.g., `let mut user1 = User { ... };`).

> [!question]- What is the difference between a Method and an Associated Function?
> A Method is tied to a specific instance of a struct and its first parameter is always `&self` (or `&mut self`). An Associated Function is tied to the struct's type itself (acting like a namespace) and does not take `self`. It is called using double colons (e.g., `Rectangle::new()`).

## 🗺️ Visual Anchor
**Diagram ID:** `STR-01`
*Reference this Mermaid diagram to visualize an instance of a Struct holding its named fields in memory:*

```mermaid
flowchart LR
    subgraph Struct Instance: user1
        direction TB
        F1["username: 'shivam'"]
        F2["email: 'shivam@example.com'"]
        F3["sign_in_count: 1"]
        F4["active: true"]
    end
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[STR-01]]
// Demonstrating structs, methods, and associated functions.

struct Rectangle {
    width: u32,
    height: u32,
}

// Implementation block for the struct
impl Rectangle {
    // Associated Function (No 'self'. Used as a constructor.)
    fn square(size: u32) -> Rectangle {
        Rectangle { width: size, height: size }
    }

    // Method (Takes '&self'. Acts on an instance.)
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    // Using the Associated Function to create an instance
    let sq = Rectangle::square(10);
    
    // Using dot notation to call the Method
    println!("Area is: {}", sq.area());
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "08_structs_explain"
```