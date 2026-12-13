---
id: FUNC-01
aliases: ["Closures", "Fn", "FnMut", "FnOnce", "move closures"]
tags: ["rust", "functional", "closures", "ownership", "concept", "status/learning"]
date: 2026-12-06
physical_diagram: "No"
---

# [[Closures: Anonymous Functions that Capture Their Environment]]

## 🧠 Synthesized Summary

Closures are anonymous functions you can save in a variable or pass as arguments to other functions. Unlike regular `fn` items, **closures can capture values from the scope in which they are defined**.

Rust automatically infers parameter and return types for closures based on how you first use them, and it automatically picks the least restrictive way to capture environment variables (immutable borrow, mutable borrow, or taking ownership).

## 💡 Active Recall

> [!question]- How do closures capture variables from their environment?
> Just like functions take parameters, closures automatically choose the minimum access level they need:
> 1. **Immutable borrow (`&T`)** — if the closure only reads the variable.
> 2. **Mutable borrow (`&mut T`)** — if the closure modifies the variable.
> 3. **Take ownership (`T`)** — if the closure consumes/moves the variable, or if you force ownership with the **`move`** keyword (essential when spawning threads).

> [!question]- What are the three `Fn` traits (`FnOnce`, `FnMut`, `Fn`), and how do they relate?
> Every closure automatically implements one or more of these traits depending on what it does with captured values:
> * **`FnOnce`**: Applies to closures that can be called **at least once**. *All* closures implement `FnOnce`. A closure that moves captured values out of its body *only* implements `FnOnce`.
> * **`FnMut`**: Applies to closures that don't move captured values out of their body, and might **mutate** captured values. Can be called more than once.
> * **`Fn`**: Applies to closures that don't move captured values out and don't mutate anything (or capture nothing). Can be called multiple times concurrently without side effects.

> [!question]- Why can't you call a closure with a `String` first and then an `i32` later?
> Even though type annotations on closures are optional, the compiler locks in a **single concrete type** for each parameter and return value the first time the closure is called. Calling it later with a different type causes a compile error.

## 💻 Implementation & Proof

```rust
use std::thread;

fn main() {
    // 1. Immutable capture (implements `Fn`)
    let factor = 10;
    let multiply = |x| x * factor;
    println!("Result: {}", multiply(5));

    // 2. Mutable capture (implements `FnMut`)
    let mut list = vec![1, 2, 3];
    let mut push_four = || list.push(4);
    push_four();
    println!("List: {:?}", list);

    // 3. `move` keyword forces ownership transfer (implements `FnOnce` / `Fn`)
    let data = vec![10, 20, 30];
    thread::spawn(move || {
        println!("From thread: {:?}", data);
    })
    .join()
    .unwrap();
}
```

## ⚙️ Bacon & Cargo Config

To run the practice file with `bacon`, update your `Cargo.toml`:

```toml
[package]
default-run = "24_closures_practice"
```