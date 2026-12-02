# Rust Lifetimes Cheat Sheet

## 1. Lifetime Syntax

| Construct              | Syntax                                            | Meaning                                                          |
| :--------------------- | :------------------------------------------------ | :--------------------------------------------------------------- |
| **Reference**          | `&'a T`                                           | Immutable reference valid for at least lifetime `'a`.            |
| **Mutable Reference**  | `&'a mut T`                                       | Exclusive mutable reference valid for at least lifetime `'a`.    |
| **Function**           | `fn f<'a>(x: &'a str) -> &'a str`                 | Output reference is tied to input `'a`.                          |
| **Multiple Lifetimes** | `fn f<'a, 'b>(x: &'a str, y: &'b str) -> &'a str` | Output depends only on `'a`; `'b` is independent.                |
| **Struct**             | `struct S<'a> { field: &'a str }`                 | Instance of `S` cannot outlive the data in `field`.              |
| **`impl` Block**       | `impl<'a> S<'a> { ... }`                          | Declares `'a` on the implementation for `S<'a>`.                 |
| **Static Reference**   | `&'static str`                                    | Data lives for the entire program (e.g., string literals).       |
| **Trait / Type Bound** | `T: 'a` or `T: 'static`                           | `T` holds no references shorter than `'a` (or owns all data).    |
| **Anonymous Elision**  | `struct S<'_>` / `&'_ str`                        | Explicit placeholder telling the compiler to infer the lifetime. |

---

## 2. The 3 Lifetime Elision Rules

The compiler applies these rules in order to omit explicit `'a` annotations. If an output reference still lacks a lifetime after Rule 3, compilation fails and requires manual annotation.

1. **Separate input lifetimes:** Every reference parameter gets its own distinct lifetime.
   - `fn foo(x: &i32, y: &i32)` → `fn foo<'a, 'b>(x: &'a i32, y: &'b i32)`
2. **Single input → all outputs:** If there is only one input lifetime, it is assigned to all output references.
   - `fn first(s: &str) -> &str` → `fn first<'a>(s: &'a str) -> &'a str`
3. **`&self` / `&mut self` → all outputs:** In methods with multiple inputs, `self`'s lifetime is assigned to all output references.
   - `fn get(&self, key: &str) -> &str` → `fn get<'a, 'b>(&'a self, key: &'b str) -> &'a str`

---

## 3. References (`&'a T`) vs. Owned Types (`T`)

| Scenario                                        | Use                        | Why                                                                                  |
| :---------------------------------------------- | :------------------------- | :----------------------------------------------------------------------------------- |
| **Reading or inspecting data**                  | `&T`                       | Zero-copy access without taking ownership.                                           |
| **Returning a slice of an input**               | `&'a str` / `&'a [T]`      | Points directly into existing memory with zero allocation.                           |
| **Creating or modifying text/data**             | `String` / `Vec<T>`        | Newly created data inside a function cannot be returned by reference (would dangle). |
| **Short-lived parsers or views**                | `Struct<'a>`               | Fast, allocation-free parsing over a buffer that already exists in a parent scope.   |
| **Long-lived structs, async tasks, or threads** | Owned (`String`, `Arc<T>`) | Avoids lifetime infections across structs and satisfies `'static` thread bounds.     |
| **Sometimes borrowing, sometimes allocating**   | `Cow<'a, str>`             | Borrows when no changes are needed; allocates an owned `String` only when mutated.   |

---

## 4. Golden Rules of Thumb

- **Annotations never extend life:** `'a` only describes relationships between scopes; it never keeps dropped data alive.
- **Non-Lexical Lifetimes (NLL):** A borrow ends at the **last line where the reference is actually used**, not at the closing curly brace `}` of its scope.
- **Start simple:** Default to owned types in structs when prototyping; introduce `&'a` references when optimizing hot paths to eliminate heap allocations.
