//! # Generic Data Types (Chapter 10.1)

// 1. GENERIC STRUCTS
// A single type parameter <T> means both x and y MUST be the same type.
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// Multiple type parameters <T, U> allow fields to have different types.
#[derive(Debug)]
struct MixedPoint<T, U> {
    x: T,
    y: U,
}

// 2. GENERIC METHODS
// We declare <T> right after `impl` so Rust knows `T` is a generic parameter.
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// We can also implement methods ONLY for a specific concrete type!
// Only Point<f32> will have this method; Point<i32> will not.
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// 3. GENERIC FUNCTIONS
// Returns the first element of any slice, regardless of its type.
fn first_element<T>(list: &[T]) -> Option<&T> {
    list.first()
}

fn main() {
    println!("--- Generic Structs ---");
    let int_point = Point { x: 5, y: 10 };
    let float_point = Point {
        x: 1.0_f32,
        y: 4.0_f32,
    };
    let mixed = MixedPoint { x: 5, y: "ten" };

    println!("int_point.x = {}", int_point.x());
    println!(
        "float_point distance = {:.2}",
        float_point.distance_from_origin()
    );
    println!("mixed = {:?}, {}, {}", mixed, mixed.x, mixed.y);

    println!("\n--- Generic Functions ---");
    let numbers = vec![10, 20, 30];
    let words = vec!["rust", "is", "fast"];

    println!("First number: {:?}", first_element(&numbers));
    println!("First word: {:?}", first_element(&words));
}
