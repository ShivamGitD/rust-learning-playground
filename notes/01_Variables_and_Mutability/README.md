---
id: VAR-01
aliases: ["Variables and Mutability", "Rust Variables", "Shadowing"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-12
physical_diagram: "Yes - VAR-01"
---

# [[Variables and Mutability]]

## 🧠 Synthesized Summary
Rust variables are immutable by default to guarantee memory safety and prevent data races, requiring the `mut` keyword to enable mutability. Constants (`const`) are strictly immutable in all scopes, require explicit type annotations, and are evaluated at compile time. Shadowing allows re-declaring a variable using the `let` keyword, creating a fresh variable binding that can hold a different value or entirely new data type under the same name.

## 💡 Active Recall
> [!question]- Why are variables in Rust immutable by default, and how do constants differ from immutable variables?
> Immutability by default prevents accidental state mutation and data races. Constants differ from immutable variables because they can never be made mutable (`mut` is invalid), require explicit type annotations, can be declared in any scope (including global), and are set to compile-time constant expressions.

> [!question]- What is variable shadowing and how does it differ from mutating a variable with `mut`?
> Shadowing occurs when a variable is re-declared using the `let` keyword with the same identifier as a previous variable. Unlike mutating with `mut` (which reuses the same binding and requires the same data type), shadowing creates a brand-new variable binding, allowing you to change both the stored value and its data type.

## 🗺️ Visual Anchor
**Diagram ID:** `VAR-01`
*Reference this Mermaid diagram to draw your physical Memory Map:*

```mermaid
flowchart LR
    subgraph Stack
        direction TB
        A[Variable: x <br> Immutable: 5]
        B[Variable: mut y <br> Value: 5 -> 6]
        C[Original text binding <br> String: "   "]
        D[Shadowed binding <br> usize: 3]
    end
    C -.shadowed by `let`.-> D
```

## 💻 Implementation & Proof
```rust
// ANCHOR: VAR-01
// Demonstrating immutability, mutability, constants, and type-changing shadowing in Rust.

// Constants are valid in global scope and require explicit type annotations
const MAX_POINTS: u32 = 100_000;

fn main() {
    // 1. Immutability by default
    let x = 5;
    // x = 6; // Compile error: cannot assign twice to immutable variable `x`

    // 2. Explicit Mutability
    let mut mutable_val = 5;
    mutable_val = 6; // Valid reassignment

    // 3. Variable Shadowing & Type Transformation
    let spaces = "   "; // Type: &str
    let spaces = spaces.len(); // Type: usize (Shadows previous `spaces` variable)

    println!("Constant: {}, Mutable: {}, Shadowed Len: {}", MAX_POINTS, mutable_val, spaces);
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
# ... other package settings ...
default-run = "01_vars_explain"
# default-run = "01_vars_practice"
```