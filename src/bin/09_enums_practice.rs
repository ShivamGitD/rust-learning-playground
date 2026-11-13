// PRACTICE TEST: Fix the compiler errors regarding Enums and Match.

enum TrafficLight {
    Red,
    Yellow,
    Green,
}

// Task 1: Fix this function.
// A match statement MUST cover all possible variants of the enum.
fn light_action(light: TrafficLight) -> &'static str {
    match light {
        TrafficLight::Red => "Stop",
        TrafficLight::Green => "Go",
        TrafficLight::Yellow => "Ready",
        // <--- FIX THIS (Handle the missing variant)
    }
}

// Task 2: Fix the enum instance creation.
// You must provide the data the variant expects.
enum Shape {
    Circle(f64),         // Expects a radius
    Rectangle(f64, f64), // Expects width and height
}

fn main() {
    let action = light_action(TrafficLight::Red);
    let ready = light_action(TrafficLight::Yellow);
    let go = light_action(TrafficLight::Green);
    println!("Action for red light: {}", action);
    println!("Are you {}!", ready);
    println!("Ge set {}", go);

    // <--- FIX THIS (Provide the missing float data for the Circle variant)
    let my_shape = Shape::Circle(6.5);

    match my_shape {
        Shape::Circle(radius) => println!("Circle with radius: {}", radius),
        Shape::Rectangle(w, h) => println!("Rectangle: {}x{}", w, h),
    }

    let your_shape = Shape::Rectangle(7.4, 8.5);

    match your_shape {
        Shape::Circle(radius) => println!("Circle with radius: {}", radius),
        Shape::Rectangle(w, h) => println!("Rectangle: {}x{}", w, h),
    }

    // Task 3: Extract the value from the Option safely.
    let secret_number = Some(42);

    // <--- FIX THIS match block.
    // It is missing the handler for the None case.
    match secret_number {
        Some(num) => println!("The secret is {}", num),
        None => println!("Number not available."),
    }
}
