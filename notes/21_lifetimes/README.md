---
id: LIFE-01
aliases: ["Lifetimes", "Lifetime Annotations", "Borrow Checker", "Static Lifetime"]
tags: ["rust", "lifetimes", "ownership", "concept", "status/learning"]
date: 2026-11-29
physical_diagram: "No"
---

# [[Lifetimes]]

## 🧠 Synthesized Summary

Every reference in Rust has a **lifetime**—the scope for which that reference is valid. Lifetimes exist for one primary reason: to prevent **dangling references** (references that point to data that has already been dropped).

Most of the time, Rust infers lifetimes automatically. However, when a function takes multiple references and returns a reference, the compiler cannot guess which input the returned reference comes from. You use **lifetime annotations** (like `'a`) to explicitly describe the relationship between input and output lifetimes.

## 💡 Active Recall

> [!question]- Do lifetime annotations change how long a value lives in memory?
> **No.** Lifetime annotations never extend or shorten the life of any value. They only *describe* the relationships between the lifetimes of multiple references so the borrow checker can verify they are safe.

> [!question]- What does `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` tell the compiler?
> It tells the compiler that the returned reference will be valid for at least as long as **both** `x` and `y` are valid—meaning the returned lifetime equals the **shorter** (overlap) of the two input lifetimes.

> [!question]- What is the `'static` lifetime?
> `'static` means the reference can live for the **entire duration of the program**. All string literals (like `"hello"`) have the type `&'static str` because their text is stored directly in the compiled binary.

> [!question]- When does a `struct` need a lifetime annotation?
> Whenever a struct holds a **reference** (like `&str`) instead of an owned type (like `String`). Writing `struct Excerpt<'a> { part: &'a str }` guarantees that an instance of `Excerpt` cannot outlive the string it borrows from.

## 💻 Implementation & Proof

```rust
// The returned reference is tied to the shorter lifetime of `x` and `y`
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// A struct holding a reference must declare a lifetime parameter
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let s1 = String::from("long string");
    let s2 = "short";
    println!("Longest: {}", longest(s1.as_str(), s2));

    let e = Excerpt { part: s2 };
    println!("Excerpt: {}", e.part);
}
```

## ⚙️ Bacon & Cargo Config

To run the practice file with `bacon`, update your `Cargo.toml`:

```toml
[package]
default-run = "21_lifetimes_practice"
```