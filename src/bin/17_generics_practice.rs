// PRACTICE TEST: Refactor concrete structs and methods to use Generics.

// Task 1: Make this struct generic over a single type `T` so it can hold ANY value, not just i32.
struct Wrapper<T> {
    value: T,
}

// Task 2: Update this `impl` block to be generic over `T`,
// and return a reference `&T` instead of `&i32`.
impl<T> Wrapper<T> {
    fn get_value(&self) -> &T {
        &self.value
    }
}

// Task 3: Define a generic struct named `Pair` that holds two fields:
// `first` of type `T`, and `second` of type `U` (so they can be different types).
// <--- FIX THIS: Define `struct Pair<T, U>` here
struct Pair<T, U> {
    first: T,
    second: U,
}

fn main() {
    // Once Tasks 1 & 2 are complete, both of these should compile!
    let int_wrap = Wrapper { value: 42 };
    let str_wrap = Wrapper {
        value: String::from("Generics!"),
    };

    println!("Wrapped int: {}", int_wrap.get_value());
    println!("Wrapped string: {}", str_wrap.get_value());

    // Once Task 3 is complete, uncomment the lines below to test `Pair`:
    let p = Pair {
        first: "Port",
        second: 8080,
    };
    println!("Pair: {} -> {}", p.first, p.second);
}
