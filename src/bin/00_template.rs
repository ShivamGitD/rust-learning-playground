//! # Topic Name: [e.g., Ownership]
//! **Date:** 2025-12-24
//! **Concept Difficulty:** [1-5]
//!
//! ## Summary (in my own words)
//! [Write 2-3 sentences here explaining the concept as if teaching a 5-year-old.
//! DO NOT copy from the book. Synthesize it.]
//!
//! ## Key Rules
//! 1. Rule one...
//! 2. Rule two...
//!
//! ## Mental Model (Diagram Reference)
//! > *See Notebook Page #42 for the Stack vs Heap drawing.*

#![allow(unused_variables)] // Stops compiler from complaining while learning

fn main() {
    // ---------------------------------------------------------
    // CONCEPT 1: [e.g., Moving Ownership]
    // ---------------------------------------------------------

    let s1 = String::from("hello");

    // NOTE: assigning s1 to s2 INVALIDATES s1.
    // Rust does this to ensure memory safety (double free error).
    let s2 = s1;

    // println!("{}, world!", s1); // <--- ERROR!
    // UNCOMMENT ABOVE to see: "value borrowed here after move"

    println!("{}, world!", s2); // This works.

    // ---------------------------------------------------------
    // CONCEPT 2: [e.g., Cloning]
    // ---------------------------------------------------------

    // If we want a deep copy (new heap data), we must use .clone()
    let s3 = s2.clone();
    println!("s2 = {}, s3 = {}", s2, s3);
}

// ---------------------------------------------------------
// COMPILER ERROR LOG
// ---------------------------------------------------------
/*
Paste tricky error messages here so you can search for them later.

Error: use of moved value: `s1`
Why it happened: I tried to use a variable after it was moved to another owner.
Fix: Use .clone() or a reference (&s1).
*/
