// PRACTICE TEST: Fix the compiler errors in this file.

fn main() {
    // Task 1: Fix the type annotation.
    // The compiler needs to know exactly what type to parse the string into.
    // (Hint: parsing "42" should result in an unsigned 32-bit integer).
    let parsed_number: u32 = "42".parse().expect("Not a number!");
    println!("Parsed: {}", parsed_number);

    // Task 2: Access the second element of the tuple.
    let coordinates: (f32, f32, f32) = (10.5, 20.0, 5.1);
    let y_axis = coordinates.1; // <--- FIX THIS LINE
    println!("Y axis is: {}", y_axis);

    // Task 3: Fix the array declaration. Arrays must contain the same data type.
    // If you want a list of different types, you should use a different compound type!
    let my_array = [1, 2, 3, 4];
    println!("Array ends with: {}", my_array[3]);

    // Task 4: Prevent the program from panicking.
    // Fix the index to access the last element safely.
    let numbers = [10, 20, 30, 40, 50];
    let last_number = numbers[4]; // <--- FIX THIS LINE
    println!("Last number is: {}", last_number);
}
