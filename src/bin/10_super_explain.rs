//! # The `super` Keyword (Chapter 7)

// This function lives in the root module of this file.
fn deliver_order() {
    println!("Order delivered to the customer!");
}

mod back_of_house {
    fn fix_incorrect_order() {
        println!("Chef is fixing the incorrect order...");

        // We use `super` to go up one level to the parent module
        // to access `deliver_order()`.
        // If we didn't use `super`, Rust would look for `deliver_order`
        // inside `back_of_house` and fail.
        super::deliver_order();
    }

    // We make this public so `main` can trigger the chain of events
    pub fn handle_complaint() {
        println!("Server: We have a complaint.");
        fix_incorrect_order();
    }
}

fn main() {
    // Calling the public function, which will eventually trigger `super::deliver_order`
    back_of_house::handle_complaint();

    // We can also call it directly from the root
    deliver_order();
}
