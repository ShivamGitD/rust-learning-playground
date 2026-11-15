// PRACTICE TEST: Fix the visibility and path errors.

mod smart_home {
    // Task 1: Fix visibility. The main function needs to access this module.
    pub mod lighting {
        // <--- FIX THIS

        // Task 2: Fix visibility. The main function needs to call this.
        pub fn turn_on_lights() {
            // <--- FIX THIS
            println!("Lights are now ON.");
        }
    }

    pub mod heating {
        pub struct Thermostat {
            pub target_temp: u32,
            // Task 3: The user needs to be able to read/write the current temp.
            pub current_temp: u32, // <--- FIX THIS
        }

        impl Thermostat {
            pub fn new(temp: u32) -> Thermostat {
                Thermostat {
                    target_temp: temp,
                    current_temp: temp,
                }
            }
        }
    }
}

// Task 4: Use the `use` keyword to bring `Thermostat` into scope
// so we don't have to write `smart_home::heating::Thermostat` in main.
// <--- ADD YOUR `use` STATEMENT HERE
use crate::smart_home::heating::Thermostat;

fn main() {
    // Task 1 & 2 Check: Call the function
    smart_home::lighting::turn_on_lights();

    // Task 3 & 4 Check: Use the struct
    let mut living_room = Thermostat::new(72);
    living_room.current_temp = 73; // This will error until Task 3 is fixed

    println!(
        "Thermostat set to {}, currently at {}",
        living_room.target_temp, living_room.current_temp
    );
}
