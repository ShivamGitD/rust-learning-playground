// PRACTICE TEST: Fix the compiler errors regarding structs and methods.

struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // Task 1: Fix the method signature. Methods MUST take a reference to self.
    fn area(&self) -> u32 {
        // <--- FIX THIS
        self.width * self.height
    }

    // Task 2: Fix this associated function to properly return a new instance.
    fn new(width: u32, height: u32) -> Rectangle {
        // <--- FIX THIS (Return a Rectangle instance using the parameters)
        Rectangle { width, height }
    }
}

fn main() {
    // Task 3: Fix the instantiation. It is missing a field.
    let rect1 = Rectangle {
        width: 30,
        height: 50, // <--- FIX THIS (add the missing field)
    };

    // Task 4: Fix the mutability error.
    // You cannot mutate a field unless the instance itself is mutable.
    let mut rect2 = Rectangle::new(10, 20); // <--- FIX THIS line
    rect2.width = 50;

    println!("The area of rect1 is: {}", rect1.area());
    println!("The area of rect2 is: {}", rect2.area());
}
