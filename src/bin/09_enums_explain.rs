//! # Enums and Pattern Matching (Chapter 6)

// 1. DEFINING AN ENUM
// Unlike structs, enums let variants hold different amounts and types of data.
enum Message {
    Quit,                       // No data
    Move { x: i32, y: i32 },    // Named data (struct-like)
    Write(String),              // Tuple data (a single String)
    ChangeColor(i32, i32, i32), // Tuple data (three integers)
}

// Enums can have methods too!
impl Message {
    fn call(&self) {
        // We will use pattern matching to print what kind of message this is
        match self {
            Message::Quit => println!("Method: Quit message"),
            Message::Move { x, y } => println!("Method: Move to {}, {}", x, y),
            Message::Write(text) => println!("Method: Write '{}'", text),
            Message::ChangeColor(r, g, b) => println!("Method: Color {},{},{}", r, g, b),
        }
    }
}

// A custom enum representing coin values
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    // The `match` operator MUST be exhaustive (handle every variant)
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    // Creating and using ALL Enum instances to satisfy the dead code checker
    let msg1 = Message::Write(String::from("hello there"));
    let msg2 = Message::Quit;
    let msg3 = Message::Move { x: 10, y: 50 };
    let msg4 = Message::ChangeColor(255, 0, 0);

    msg1.call();
    msg2.call();
    msg3.call();
    msg4.call();

    // Using ALL Coin variants
    println!("A penny is worth {} cents", value_in_cents(Coin::Penny));
    println!("A nickel is worth {} cents", value_in_cents(Coin::Nickel));
    println!("A dime is worth {} cents", value_in_cents(Coin::Dime));
    println!("A quarter is worth {} cents", value_in_cents(Coin::Quarter));

    // 2. THE OPTION ENUM (Rust's safer alternative to Null)
    // The compiler automatically brings Option, Some, and None into scope.
    let some_number = Some(5); // Inferred as Option<i32>
    let absent_number: Option<i32> = None; // Must annotate type for None

    // You MUST extract the value safely using match:
    match some_number {
        Some(val) => println!("The safely extracted number is: {}", val),
        None => println!("There was no number!"),
    }

    match absent_number {
        Some(val) => println!("This won't print, value is {}", val),
        None => println!("Safely handled the null case!"),
    }
}
