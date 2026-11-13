---
id: SLC-01
aliases:
  - Slices
  - String Slices
  - Array Slices
tags:
  - rust
  - concept
  - status/learning
date: 2026-11-13
physical_diagram: Yes - SLC-01
---

# [[Slices]]

## 🧠 Synthesized Summary
A **Slice** lets you reference a contiguous sequence of elements within a collection rather than the whole collection. Because slices are references, they do not take ownership of the underlying data. A string slice (`&str`) is composed of two things under the hood: a pointer to the starting byte of the slice, and the length of the slice. Slices are incredibly powerful because they tie the reference to the actual data; if you try to modify or clear the original collection while a slice exists, the compiler will stop you, preventing out-of-sync bugs.

## 💡 Active Recall
> [!question]- What two pieces of information make up a slice under the hood?
> A slice consists of a pointer to the starting element (index) in the original collection, and a length indicating how many elements the slice covers.

> [!question]- Why is returning a slice (`&str`) safer than returning a numeric index (`usize`) to find a word in a string?
> If you return a numeric index, it is disconnected from the string's state. If the string is cleared (`s.clear()`), the numeric index becomes invalid, but the compiler won't catch it. If you return a slice, it acts as an immutable borrow. The compiler will prevent you from clearing or modifying the string while the slice is still being used.

> [!question]- Are slices only used for Strings?
> No. You can take a slice of any contiguous collection, such as arrays or vectors. For example, `&a[1..3]` creates an array slice of type `&[i32]`.

## 🗺️ Visual Anchor
**Diagram ID:** `SLC-01`
*Reference this Mermaid diagram to visualize how a string slice points to the middle of heap data:*

```mermaid
flowchart LR
    subgraph Stack["Stack Memory"]
        direction TB
        S1["s (Owner) <br> ptr, len: 11, cap: 11"]
        Slice["world (Slice &str) <br> ptr to index 6, len: 5"]
    end
    subgraph Heap["Heap Memory"]
        direction TB
        Data["h e l l o , _ w o r l d"]
    end
    
    S1 -->|Owns| Data
    Slice -.->|Borrows| Data
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[SLC-01]]
// Demonstrating string and array slices.

fn main() {
    let s = String::from("hello world");

    // String Slices (&str)
    let hello = &s[0..5];
    let world = &s[6..11];
    
    // Array Slices (&[T])
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3]; // contains [2, 3]
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "07_slices_explain"
```