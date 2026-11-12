---
id: FUN-01
aliases: ["Functions", "Statements and Expressions", "Return Values"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-12
physical_diagram: "Yes - FUN-01"
---

# [[Functions]]

## 🧠 Synthesized Summary
In Rust, functions are declared using the `fn` keyword. You must explicitly declare the data type of every parameter. The most critical concept to understand in Rust functions is the difference between **Statements** (which perform an action but do not return a value, ending in `;`) and **Expressions** (which evaluate to a resulting value and do *not* end in `;`). Functions return the value of the final expression in their block.

## 💡 Active Recall
> [!question]- What is the difference between a Statement and an Expression in Rust?
> Statements are instructions that perform an action and do not return a value (like `let y = 6;`). Expressions evaluate to a resulting value (like `5 + 6` or calling a function). If you add a semicolon to the end of an expression, you turn it into a statement, and it will no longer return a value.

> [!question]- Do you have to use the `return` keyword to return a value from a function?
> No. While you can use `return` for early returns, the idiomatic way to return a value in Rust is to leave the semicolon off the very last expression in the function body.

> [!question]- Why must function parameters have explicit type annotations?
> Because Rust is statically typed, requiring explicit types in function signatures means the compiler never has to guess what you mean or look elsewhere in your code to figure it out. It speeds up compilation and guarantees type safety at the function boundary.

## 🗺️ Visual Anchor
**Diagram ID:** `FUN-01`
*Reference this Mermaid diagram to visualize the data flow of Statements vs. Expressions:*

```mermaid
flowchart TD
    subgraph Function Body
        direction TB
        S[Statement: <br> let x = 5;] -->|No Value Returned <br> Unit Type: ()| Null(( ))
        E[Expression: <br> x + 1] -->|Evaluates To <br> and Returns| R(6)
    end
    style S stroke:#f66,stroke-width:2px
    style E stroke:#6f6,stroke-width:2px
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[FUN-01]]
// Demonstrating function parameters, return types, statements, and expressions.

fn main() {
    let sum = add_numbers(5, 7);
    println!("The sum is: {}", sum);
}

// Function with parameters (must have explicit types)
// and a return type (indicated by ->)
fn add_numbers(x: i32, y: i32) -> i32 {
    // This is a STATEMENT (ends with ;)
    let _print_action = println!("Adding {} and {}", x, y);
    
    // This is an EXPRESSION (no ; at the end). 
    // It evaluates to x + y and automatically returns it.
    x + y 
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
# ... other package settings ...
default-run = "03_functions_explain"
```