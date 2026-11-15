// EXPERIMENT: Advanced Vector Concepts

#[derive(Debug)] // Allows printing the whole enum for debugging if needed
enum Data {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    // --- Task 1: Multiple Types in a Vector ---
    // Create a vector named `row` containing one of each `Data` variant.
    let row = vec![
        // <--- FIX THIS: Add an Int, a Float, and a Text variant here
        Data::Int(3),
        Data::Float(2.5),
        Data::Text(String::from("Data")),
    ];

    for cell in &row {
        match cell {
            // <--- FIX THIS: Add match arms for Int, Float, and Text to print their inner values
            Data::Int(val) => println!("The integer value is {}", val),
            Data::Float(val) => println!("The float value is {}", val),
            Data::Text(val) => println!("The text is {}", val),
        }
    }

    // --- Task 2: Borrow Checker vs Reallocation ---
    // The following block will NOT compile because `first` holds an immutable
    // reference to the vector's heap memory, and `push` might reallocate that memory,
    // which would leave `first` pointing to garbage!
    //
    // FIX THIS by reordering the lines so that the immutable borrow (`first`)
    // is read and dropped BEFORE the mutable borrow (`v.push`) happens.

    let mut v = vec![10, 20, 30];

    let first = &v[0];
    println!("The first element was: {}", first);
    v.push(40);

    // To satisfy the zero-warning rule, print the whole vector at the very end
    println!("Final vector: {:?}", v);
}
