// PRACTICE TEST: Fix the vector errors and safely handle out-of-bounds.

fn main() {
    // Task 1: Create a mutable vector containing 10, 20, 30 using the macro.
    // let mut numbers = <--- FIX THIS
    let mut numbers: Vec<i32> = vec![10];
    numbers.push(20);
    numbers.push(30);

    // Task 2: Safely check for the 10th element (index 9) using `.get()`
    // Do NOT use `&numbers[9]`.
    // let out_of_bounds = <--- FIX THIS (Use .get(9))
    let out_of_bounds = numbers.get(9);

    // match out_of_bounds {
    // <--- FIX THIS: Handle the Some case by printing the value
    // <--- FIX THIS: Handle the None case by printing an error message
    // }
    match out_of_bounds {
        Some(val) => println!("The element is already out of bounds {}", val),
        None => println!("The element is out of bounds."),
    };

    // Task 3: Iterate mutably and multiply each element by 2.
    // for num in &mut numbers {
    // <--- FIX THIS (Use the dereference operator `*` to multiply num by 2)
    // }
    for num in &mut numbers {
        *num *= 2;
    }

    // Task 4: Iterate immutably and print the updated vector to satisfy the linter
    for num in &numbers {
        println!("Updated number: {}", num);
    }
}
