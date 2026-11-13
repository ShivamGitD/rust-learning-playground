---
id: VAR-01
aliases: ["Variables and Mutability", "Shadowing in Rust", "Constants in Rust"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-13
physical_diagram: "Yes - VAR-01"
---

# [[Variables and Mutability]]

## 🧠 Synthesized Summary
In Rust, variables are immutable by default to enforce safety and concurrency guarantees. Mutability must be explicitly opted into using the `mut` keyword. Constants (`const`) are strictly immutable, computed at compile time, and require an explicit type annotation. Shadowing enables redeclaring a variable with the `let` keyword, creating a brand new variable that can even change data type while reusing the existing name.

## 💡 Active Recall
> [!question]- Why are variables in Rust immutable by default, and how do you enable mutability?
> Immutability is the default to guarantee safety and prevent data races in concurrent code. To allow mutation, explicitly add the `mut` keyword during variable declaration (e.g., `let mut x = 5;`).

> [!question]- How does variable shadowing differ from declaring a variable as `mut`?
> Mutability (`let mut`) allows modifying the value inside an existing variable without changing its type. Shadowing (`let`) creates a brand-new variable with the same name, allowing both the value and the underlying data type to change.

> [!question]- What are the strict rules for defining constants in Rust?
> Constants are declared with `const`, cannot be marked `mut`, require an explicit type annotation (e.g., `const MAX: u32 = 100;`), and must be set to expressions that can be computed at compile time.

## 🗺️ Visual Anchor
**Diagram ID:** `VAR-01`
*Reference this Mermaid diagram to draw your physical Memory Map:*

```mermaid
flowchart LR
    subgraph Stack
        direction TB
        A[Variable: x <br> Value: 5]
        B[Variable: mut_x <br> Value: 6]
        C[Variable: spaces <br> Value: 3]
    end
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[VAR-01]]
// Demonstrating variable immutability, mutability, and shadowing.

const MAX_POINTS: u32 = 100_000;

fn main() {
    let x = 5;
    // x = 6; // Compiler Error!
    
    let mut mut_x = 5;
    mut_x = 6; // Valid
    
    let spaces = "   "; // &str
    let spaces = spaces.len(); // usize (Shadowing changed the type!)
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "01_vars_explain"
```