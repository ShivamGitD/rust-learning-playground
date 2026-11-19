---
id: TRAIT-01
aliases: ["Traits", "Trait Bounds", "Shared Behavior"]
tags: ["rust", "traits", "concept", "status/learning"]
date: 2026-11-19
physical_diagram: "No"
---

# [[Traits]]

## 🧠 Synthesized Summary

A **Trait** defines shared behavior that different types can implement—similar to an `interface` in TypeScript or Java. Traits allow you to constrain generic types (using **Trait Bounds**) so the compiler knows a generic type `T` is guaranteed to have specific methods.

You can also provide **default implementations** for methods inside a trait definition, which implementing types can either use as-is or override.

## 💡 Active Recall

> [!question]- Why do we need Trait Bounds with Generics?
> By itself, a generic type `T` could be anything, so the compiler won't let you call methods (like printing or comparing) on it. A trait bound like `fn notify<T: Summary>(item: &T)` guarantees that `T` implements `Summary`, unlocking its methods.

> [!question]- What is the difference between `item: &impl Summary` and `fn notify<T: Summary>(item: &T)`?
> `impl Trait` is clean syntactic sugar for simple cases. The explicit `<T: Summary>` trait bound is required when you need multiple parameters to be the exact same concrete type (e.g., `fn compare<T: Summary>(a: &T, b: &T)`).

> [!question]- What is the Orphan Rule?
> You can only implement a trait on a type if **either the trait or the type** is local to your current crate. You cannot implement an external trait (like `Display`) on an external type (like `Vec<T>`).

## 💻 Implementation & Proof

```rust
pub trait Summary {
    fn summarize(&self) -> String;

    // Default implementation
    fn preview(&self) -> String {
        format!("(Read more: {}...)", self.summarize())
    }
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

// Trait as a parameter
fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}
```

## ⚙️ Bacon & Cargo Config

To run the practice file with `bacon`, update your `Cargo.toml`:

```toml
[package]
default-run = "18_traits_practice"
```