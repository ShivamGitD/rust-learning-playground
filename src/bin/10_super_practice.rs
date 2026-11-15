// PRACTICE TEST: Fix the path errors using `super`.

fn trigger_alarm() {
    println!("ALARM RINGING!");
}

mod secure_facility {

    pub mod server_room {
        pub fn breach_detected() {
            println!("Unauthorized access in the server room!");

            // Task 1: Fix this function call.
            // `trigger_alarm` is located two levels up in the root module.
            // You need to go up from `server_room` to `secure_facility`,
            // and then up AGAIN to the root where `trigger_alarm` lives!
            super::super::trigger_alarm(); // <--- FIX THIS
        }
    }
}

fn main() {
    secure_facility::server_room::breach_detected();
}
