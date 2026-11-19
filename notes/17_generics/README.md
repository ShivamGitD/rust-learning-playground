---
id: GEN-01
aliases: ["Generics", "Generic Data Types", "Monomorphization"]
tags: ["rust", "generics", "concept", "status/learning"]
date: 2026-11-19
physical_diagram: "No"
---

# [[Generic Data Types]]

## 🧠 Synthesized Summary

Generics are abstract stand-ins for concrete types (commonly named `T`, `U`, `E`, etc.). They allow you to define functions, structs, enums, and methods that operate on many different data types without repeating code.

Crucially, generics in Rust have **zero runtime cost**. At compile time, Rust performs **Monomorphization**: it looks at every concrete type you used with a generic and generates specialized, concrete machine code for each one.

## 💡 Active Recall

> [!question]- Do generics slow down a Rust program at runtime?
> No. Through **monomorphization**, the compiler replaces generic placeholders with concrete types during compilation, producing the exact same machine code as if you had written each version manually.

> [!question]- Why do we write `impl<T> Point<T>` instead of just `impl Point<T>`?
> Declaring `<T>` right after `impl` tells Rust that `T` is a generic type parameter, not a concrete struct literally named `T`.

> [!question]- Can a struct have multiple different generic type parameters?
> Yes. For example, `struct Point<T, U> { x: T, y: U }` allows `x` and `y` to be completely different types (like an `i32` and an `f64`).

## 💻 Implementation & Proof

```rust
// Generic Struct with two type parameters
struct Point<T, U> {
    x: T,
    y: U,
}

// Generic Method Implementation
impl<T, U> Point<T, U> {
    fn get_x(&self) -> &T {
        &self.x
    }
}

fn main() {
    let p1 = Point { x: 5, y: 10.4 };       // Point<i32, f64>
    let p2 = Point { x: "Hello", y: 'c' };  // Point<&str, char>
    println!("p1.x = {}, p2.x = {}", p1.get_x(), p2.get_x());
}
```

## ⚙️ Bacon & Cargo Config

To run the practice file with `bacon`, update your `Cargo.toml`:

```toml
[package]
default-run = "17_generics_practice"
```