---
id: VEC-01
aliases: ["Vectors", "Vec<T>", "Dynamic Arrays"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-15
physical_diagram: "Yes - VEC-01"
---

# [[Vectors]]

## 🧠 Synthesized Summary
A Vector (`Vec<T>`) is a dynamically sized array allocated on the heap. Unlike standard arrays (`[T; N]`) which have a fixed size known at compile time, vectors can grow and shrink at runtime. Vectors enforce type safety; a single vector can only store elements of the same data type.

## 💡 Active Recall
> [!question]- How do you create a new empty vector versus a pre-populated one?
> Use `Vec::new()` to create an empty vector (you usually need to annotate the type, e.g., `Vec<i32>`). Use the `vec![]` macro to create a vector pre-populated with values, which allows the compiler to infer the type.

> [!question]- What is the difference between reading an element with `&v[index]` versus `v.get(index)`?
> Direct indexing (`&v[100]`) will cause the program to panic and crash if the index is out of bounds. The `.get(100)` method returns an `Option<&T>`, allowing you to safely handle a `None` variant without crashing.

> [!question]- Why do you need the dereference operator (`*`) when iterating mutably?
> When you iterate with `for i in &mut v`, `i` is a mutable reference (`&mut T`) pointing to the element on the heap. To change the actual underlying value, you must use `*i` to follow the pointer to the data itself.

## 🗺️ Visual Anchor
**Diagram ID:** `VEC-01`
*Reference this Mermaid diagram to draw your physical Memory Map showing a Vector on the stack pointing to the heap:*

```mermaid
flowchart LR
    subgraph Stack["Stack Memory"]
        direction TB
        subgraph VecInst["Vec&lt;i32&gt;"]
            ptr["ptr: (Memory Address)"]
            cap["capacity: 4"]
            len["len: 3"]
        end
    end
    subgraph Heap["Heap Memory"]
        direction TB
        el1["10 (index 0)"]
        el2["20 (index 1)"]
        el3["30 (index 2)"]
    end
    ptr --> el1
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[VEC-01]]
fn main() {
    // 1. Creation
    let mut v1: Vec<i32> = Vec::new();
    v1.push(10); // Adding elements

    let mut v2 = vec![1, 2, 3]; // Using macro

    // 2. Safe vs Unsafe Reading
    // let bad = &v2[100]; // panics!
    match v2.get(100) {
        Some(val) => println!("Found: {}", val),
        None => println!("Out of bounds!"), // safely handled
    }

    // 3. Mutable Iteration
    for i in &mut v2 {
        *i += 50; // Dereference operator changes the actual value
    }
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "11_vectors_explain"
```