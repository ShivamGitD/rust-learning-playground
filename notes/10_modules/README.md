---
id: MOD-01
aliases: ["Packages", "Crates", "Modules", "Visibility", "Paths"]
tags: ["rust", "concept", "status/learning"]
date: 2026-11-15
physical_diagram: "Yes - MOD-01"
---

# [[Packages, Crates, and Modules]]

## 🧠 Synthesized Summary
Rust's module system helps manage scope and privacy. A **Package** is built with Cargo and can contain multiple **Crates** (binaries or one library). Within a crate, you use **Modules** (`mod`) to group related code together. By default, everything inside a module (functions, structs, other modules) is **private** to its parent. To allow outside code to use an item, you must explicitly mark it with the `pub` keyword (making it public). You reference items using **Paths**, either absolute (starting with `crate::`) or relative (starting with `super::` or `self::`), and you can bring paths into scope using the `use` keyword.

## 💡 Active Recall
> [!question]- What is the difference between a Package and a Crate?
> A **Package** is a bundle of one or more crates that provides a set of functionality, defined by a `Cargo.toml` file. A **Crate** is a tree of modules that produces an executable (binary crate) or a library (library crate).

> [!question]- Are functions inside a module public or private by default?
> Everything in Rust is **private** by default. A parent module cannot see the internal items of its child modules unless those items are explicitly marked with `pub`. However, child modules *can* see everything in their parent modules.

> [!question]- What does the `use` keyword do?
> It acts like creating a symbolic link in the filesystem. It brings a path into the current scope so you don't have to write out the full path (e.g., `crate::front_of_house::hosting::add_to_waitlist()`) every single time.

## 🗺️ Visual Anchor
**Diagram ID:** `MOD-01`
*Reference this Mermaid diagram to visualize the module tree and absolute paths:*

```mermaid
flowchart TD
    Crate["crate (Root)"] --> FOH["mod front_of_house"]
    Crate --> BOH["mod back_of_house"]
    FOH --> Hosting["pub mod hosting"]
    Hosting --> Add["pub fn add_to_waitlist()"]
    BOH --> Cook["fn cook_order()"]
    
    style Add stroke:#6f6,stroke-width:2px
    style Cook stroke:#f66,stroke-width:2px
```

## 💻 Implementation & Proof
```rust
// ANCHOR: [[MOD-01]]
// Demonstrating modules, visibility, and paths.

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("Added to waitlist!");
        }
    }
}

// Bringing the path into scope
use crate::front_of_house::hosting;

fn main() {
    // Calling via the brought-in scope
    hosting::add_to_waitlist();
    
    // Calling via Absolute Path
    crate::front_of_house::hosting::add_to_waitlist();
}
```

## ⚙️ Bacon & Cargo Config
To run this specific file with `bacon`, update your `Cargo.toml`:
```toml
[package]
default-run = "10_modules_explain"
```