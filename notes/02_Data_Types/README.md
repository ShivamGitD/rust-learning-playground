## id: DTY-01 aliases: ["Data Types", "Scalar Types", "Compound Types", "Tuples", "Arrays"] tags: ["rust", "concept", "status/learning"] date: 2026-11-12 physical_diagram: "Yes - DTY-01"

# [[Data Types]]

## 🧠 Synthesized Summary

Rust is a statically typed language, meaning the compiler must know the data type of all variables at compile time. Types are divided into [[Scalar Types]] (single values like integers, floats, booleans, and 4-byte Unicode characters) and [[Compound Types]] (groupings of values). The two primary compound types are [[Tuples]] (fixed-length collections of mixed types) and [[Arrays]] (fixed-length collections of a single type, stored entirely on the stack).

  

## 💡 Active Recall

> [!question]- What is the primary difference between a Tuple and an Array in Rust?
> 
> Both have a fixed length that cannot grow or shrink. However, a Tuple can contain mixed data types (e.g., an `i32` and a `f64`), while an Array must contain elements of the exact same data type.
> 
>   

> [!question]- How does Rust handle accessing an array index that is out of bounds?
> 
> Unlike C or C++, which might silently allow invalid memory access, Rust performs runtime bounds checking. If you try to access an index past the end of an array, the program will instantly panic and exit to guarantee memory safety.
> 
>   

> [!question]- How much memory does a `char` take up in Rust, and why?
> 
> A `char` in Rust takes up 4 bytes. It represents a Unicode Scalar Value, meaning it can store much more than just standard ASCII, including accented letters, Chinese/Japanese/Korean ideographs, and emojis.
> 
>   

## 🗺️ Visual Anchor

**Diagram ID:** `DTY-01`_Reference this Mermaid diagram to draw your physical Memory Map showing compound types on the stack:_

  

Code snippet

```
flowchart LR
    subgraph Stack Memory
        direction TB
        subgraph Array: [i32; 3]
            direction TB
            A1[Index 0: 10]
            A2[Index 1: 20]
            A3[Index 2: 30]
        end
        subgraph Tuple: (i32, f64, char)
            direction TB
            T0[Index 0: 500]
            T1[Index 1: 6.4]
            T2[Index 2: '😻']
        end
    end
```

## 💻 Implementation & Proof

Rust

```
// ANCHOR: [[DTY-01]]
// Demonstrating Rust's Scalar and Compound data types and how to access them.

fn main() {
    // --- SCALAR TYPES ---
    let age: u8 = 24; // Unsigned 8-bit integer
    let weight: f32 = 65.5; // 32-bit floating point
    let is_learning: bool = true; // Boolean
    let cat_emoji: char = '😻'; // 4-byte Unicode character

    // --- COMPOUND TYPES ---
    
    // 1. TUPLE (Mixed types, fixed length)
    let person: (&str, i32, f64) = ("Shivam", 24, 5.9);
    
    // Accessing Tuple: Destructuring
    let (name, person_age, height) = person;
    println!("Name from destructuring: {}", name);
    
    // Accessing Tuple: Dot Notation
    println!("Age from dot notation: {}", person.1);

    // 2. ARRAY (Same types, fixed length, stack allocated)
    let months: [&str; 3] = ["Jan", "Feb", "Mar"];
    
    // Accessing Array: Zero-based Indexing
    println!("First month: {}", months[0]);
    
    // Array initialization shorthand: creates [3, 3, 3, 3, 3]
    let repeated = [3; 5];
    println!("Repeated array first element: {}", repeated[0]);
}
```

## ⚙️ Bacon & Cargo Config

To run this specific file with `bacon`, update your `Cargo.toml`:

Ini, TOML

```
[package]
# ... other package settings ...
default-run = "02_data_types_explain"
```