// EXPERIMENT: Advanced Option & Match

// Task 1: Complete the plus_one function.
// It should extract the inner value, add 1, and wrap it back in `Some`.
// If there is no value, it should just return `None`.
fn plus_one(x: Option<i32>) -> Option<i32> {
    x.map(|x| x + 1)
    // match x {
    //     Some(x) => Some(x + 1),
    //     None => None,
    // }
}

// A custom enum to put INSIDE our Option
#[derive(Debug)] // This allows us to print the enum using {:?}
enum IceCream {
    Vanilla,
    Chocolate,
}

fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let absent = plus_one(None);

    // We use {:?} (Debug formatter) because Option and custom Enums
    // do not support the standard {} display formatter by default.
    println!("5 + 1 = {:?}", six);
    println!("None + 1 = {:?}", absent);

    // --- Testing Task 2 ---
    // Task 2: Match an Enum inside an Option!
    let my_treat = Some(IceCream::Chocolate);
    let your_treat = Some(IceCream::Vanilla);

    match my_treat {
        Some(IceCream::Vanilla) => println!("Here is you Vanilla icecream"),
        Some(IceCream::Chocolate) => println!("Here is you Chocolate icecream"),
        None => println!("You won't get any treat."),
    }
    match your_treat {
        Some(IceCream::Vanilla) => println!("Here is you Vanilla icecream"),
        Some(IceCream::Chocolate) => println!("Here is you Chocolate icecream"),
        None => println!("You won't get any treat."),
    }
}
