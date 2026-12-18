---
id: CARGO-01
aliases: ["Cargo", "Crates.io", "Doc Comments", "Doctests", "Workspaces", "pub use"]
tags: ["rust", "cargo", "documentation", "workspaces", "concept", "status/learning"]
date: 2026-12-18
physical_diagram: "No"
---

# [[More About Cargo and Crates.io]]

## 🧠 Synthesized Summary

Chapter 14 covers the tooling and API-design features Cargo gives you as projects grow beyond a single crate:

1. **Release Profiles (`[profile.dev]` / `[profile.release]`):** Tune compiler optimization levels (`opt-level = 0..=3`) in `Cargo.toml`.
2. **Documentation Comments (`///` and `//!`) & Doctests:** Markdown comments generate HTML docs via `cargo doc --open`, and code blocks inside them are **automatically compiled and run as tests** by `cargo test`.
3. **Re-exporting with `pub use`:** Expose deeply nested internal items at the crate root so your public API stays clean and ergonomic.
4. **Cargo Workspaces:** Group multiple related crates (e.g., a binary crate + library crates) under one root `Cargo.toml` so they share a single `Cargo.lock` and `target/` directory.

## 💡 Active Recall

> [!question]- What is the difference between `///` and `//!` documentation comments?
> * **`///` (outer doc comment):** Documents the item that **follows** it (a function, struct, module, enum, etc.).
> * **`//!` (inner doc comment):** Documents the **enclosing** item (typically placed at the top of `src/lib.rs` or a module file to document the whole crate or module).

> [!question]- How does `cargo test` interact with `///` documentation comments?
> Any Rust code block inside a `///` doc comment is compiled and executed as a **doctest** when you run `cargo test` (or `cargo test --doc`). This guarantees your documentation examples never go stale.

> [!question]- Why use `pub use` to re-export internal modules?
> Your internal code organization (e.g., `my_crate::kinds::PrimaryColor`) may be deeply nested for maintainability, while users of your crate prefer a flat, convenient import (`my_crate::PrimaryColor`). `pub use` bridges the gap and lists the re-exports on the front page of `cargo doc`.

> [!question]- What do crates inside a Cargo workspace share?
> They share a single **`Cargo.lock`** file (ensuring consistent dependency versions across all crates) and a single **`target/`** directory (avoiding recompiling shared dependencies multiple times).

## 💻 Implementation & Proof

```rust
//! # My Math Crate
//!
//! Utilities for quick arithmetic checks.

pub use self::ops::add_one;

pub mod ops {
    /// Adds one to the number given.
    ///
    /// # Examples
    ///
    /// ```
    /// let arg = 5;
    /// let answer = my_crate::add_one(arg);
    /// assert_eq!(6, answer);
    /// ```
    pub fn add_one(x: i32) -> i32 {
        x + 1
    }
}
```

## ⚙️ Bacon & Cargo Config

Build and open HTML documentation for a crate:

```bash
cargo doc --open
```

Run only documentation tests (note: doctests only run on **library** crates, not `src/bin/` binaries):

```bash
cargo test --doc
```

Customize optimization levels in `Cargo.toml`:

```toml
[profile.dev]
opt-level = 1 # Slightly faster dev builds without slow release compile times

[profile.release]
opt-level = 3 # Maximum runtime optimization (default for --release)
```