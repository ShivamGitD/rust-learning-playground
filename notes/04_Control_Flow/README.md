---
id: CON-01
aliases: ["Control Flow", "If Expressions", "Loops", "While", "For"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-12
physical_diagram: "Yes - CON-01"
---

# [[Control Flow]]

## 🧠 Synthesized Summary
Rust uses standard control flow tools like `if`, `loop`, `while`, and `for`. The critical distinction in Rust is that `if` blocks and `loop` blocks are **Expressions**, meaning they evaluate to a value and can be assigned directly to a variable (e.g., `let x = if true { 1 } else { 0 };`). Additionally, Rust conditions *must* be explicit booleans; it will not automatically convert integers like `1` or `0` to true/false. 

## 💡 Active Recall
> [!question]- Why will `if number { ... }` cause a compiler error if `number` is an integer?
> Rust requires `if` conditions to evaluate strictly to a `bool`. It does not perform automatic type coercion from integers to booleans like C or JavaScript. You must write `if number != 0 { ... }`.

> [!question]- When assigning the result of an `if` expression to a variable, what strict rule must both the `if` and `else` blocks follow?
> The values returned by the `if` arm and the `else` arm must be of the exact same data type. Rust must know the definitive type of the variable at compile time.

> [!question]- What is the difference between `loop`, `while`, and `for`?
> `loop` runs infinitely until explicitly stopped with `break` (and can return a value). `while` runs as long as a conditional evaluates to true. `for` safely iterates over a collection (like an array) and is the most idiomatic loop in Rust.

## 🗺️ Visual Anchor
**Diagram ID:** `CON-01`
*Reference this Mermaid diagram to visualize an `if` expression returning a value to a variable binding:*

```mermaid
flowchart TD
    Start([let x =]) --> Condition{"if condition == true"}
    Condition -->|True| BlockA["{ 5 }"]
    Condition -->|False| BlockB["{ 10 }"]
    BlockA --> Return[Assigns to x]
    BlockB --> Return
    style Condition fill:#f96,stroke:#333,stroke-width:2px
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[CON-01]]
// Demonstrating returning values from loops and if expressions.

fn main() {
    // 1. If Expression assigned to a variable
    let condition = true;
    let number = if condition { 5 } else { 6 }; // Both arms must be i32!
    
    // 2. Returning a value from a `loop`
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // Returns 20 out of the loop
        }
    };
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
# ... other package settings ...
default-run = "04_control_flow_explain"
```