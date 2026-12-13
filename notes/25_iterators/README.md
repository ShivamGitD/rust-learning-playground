---
id: FUNC-02
aliases: ["Iterators", "Iterator Trait", "Iterator Adaptors", "Zero-Cost Abstractions"]
tags: ["rust", "functional", "iterators", "performance", "concept", "status/learning"]
date: 2026-12-07
physical_diagram: "No"
---

# [[Processing a Series of Items with Iterators]]

## 🧠 Synthesized Summary

Iterators allow you to process a sequence of items one at a time in a declarative, functional style. In Rust, iterators are **lazy**—they do zero work until you call a **consuming adaptor** (like `.collect()` or `.sum()`).

Iterators are one of Rust's primary **zero-cost abstractions**: chaining `.iter().filter().map().collect()` compiles down to the exact same fast machine code as a hand-written `for` loop, without bounds-checking overhead.

## 💡 Active Recall

> [!question]- What does the `Iterator` trait require you to implement?
> Only one associated type (`type Item`) and one method (`fn next(&mut self) -> Option<Self::Item>`). Every other method (`map`, `filter`, `sum`, `collect`, etc.) comes with a default implementation built on top of `next()`.

> [!question]- What is the difference between `.iter()`, `.iter_mut()`, and `.into_iter()`?
> * **`.iter()`**: Produces **immutable references** (`&T`). The original collection stays intact.
> * **`.iter_mut()`**: Produces **mutable references** (`&mut T`), allowing in-place modification.
> * **`.into_iter()`**: **Consumes** the collection and yields **owned values** (`T`). Calling `for x in vec` implicitly calls `.into_iter()`.

> [!question]- What is the difference between *Iterator Adaptors* and *Consuming Adaptors*?
> * **Iterator Adaptors** (e.g., `.map()`, `.filter()`, `.enumerate()`, `.skip()`) transform one iterator into another iterator. Because iterators are lazy, they do nothing on their own.
> * **Consuming Adaptors** (e.g., `.collect()`, `.sum()`, `.count()`, `.for_each()`) call `.next()` repeatedly and trigger actual execution, consuming the iterator.

> [!question]- How do iterators improve `minigrep` in Chapter 13.3?
> 1. `Config::build` takes `impl Iterator<Item = String>` (such as `env::args()`) and uses `.next()` directly—eliminating `.clone()` allocations and index bounds checks.
> 2. `search` uses `contents.lines().filter(|line| line.contains(query)).collect()`, removing mutable `results` vectors and imperative `for` loops.

## 💻 Implementation & Proof

```rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    // Lazy pipeline: filter even numbers, square them, then consume into a Vec
    let even_squares: Vec<i32> = numbers
        .iter()
        .filter(|&&x| x % 2 == 0)
        .map(|&x| x * x)
        .collect();

    assert_eq!(even_squares, vec![4, 16, 36]);
}
```

## ⚙️ Bacon & Cargo Config

To run the practice file with `bacon`, update your `Cargo.toml`:

```toml
[package]
default-run = "25_iterators_practice"
```