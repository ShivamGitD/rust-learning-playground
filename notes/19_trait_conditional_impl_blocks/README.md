---
id: TRAIT-03
aliases: ["Conditional Impl Blocks", "Blanket Implementations", "Conditional Methods"]
tags: ["rust", "traits", "generics", "concept", "status/learning"]
date: 2026-11-19
physical_diagram: "No"
---

# [[Conditional Impl Blocks]]

## 🧠 Synthesized Summary

By placing trait bounds on an `impl` block that uses generic type parameters, you can unlock two powerful patterns in Rust:

1. **Conditional Method Implementations:** You can define methods on a generic struct that *only exist* when its inner type `T` implements specific traits. Every `Pair<T>` gets `new()`, for example, but only a `Pair<T>` where `T: Display + PartialOrd` gets `cmp_display()`.
2. **Blanket Implementations:** You can conditionally implement a trait for *any* type that already implements another trait. The Rust standard library uses this heavily—for example, it implements `ToString` for every type that implements `Display`, which is why you can call `.to_string()` on integers, floats, and custom structs automatically.

## 💡 Active Recall

> [!question]- How do you make a method on `Pair<T>` available ONLY when `T` implements `Display` and `PartialOrd`?
> Create a separate `impl` block with trait bounds: `impl<T: Display + PartialOrd> Pair<T> { ... }`.

> [!question]- What is a Blanket Implementation, and what is the most famous example in `std`?
> A blanket implementation implements a trait for every generic type `T` that satisfies a trait bound. The classic `std` example is `impl<T: Display> ToString for T`, which automatically gives `.to_string()` to anything that implements `Display`.

## 💻 Implementation & Proof

```rust
use std::fmt::Display;

struct Pair<T> {
    x: T,
    y: T,
}

// 1. Unconditional impl: Available for ALL Pair<T>
impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

// 2. Conditional impl: Available ONLY if T implements Display + PartialOrd
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

// 3. Blanket impl pattern (How Rust's std library gives `.to_string()` to Display types)
// impl<T: Display> ToString for T {
//     ...
// }

fn main() {
    let p = Pair::new(10, 25);
    p.cmp_display(); // Works because i32 implements Display + PartialOrd
}
```