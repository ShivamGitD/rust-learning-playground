//! # Closures: Anonymous Functions that Capture Their Environment (Chapter 13.1)

use std::thread;

#[derive(Debug, PartialEq, Copy, Clone)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        // `unwrap_or_else` takes a closure `|| ...` that only runs if `user_preference` is `None`.
        // Notice how the closure captures `&self` from the surrounding method scope!
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let mut num_red = 0;
        let mut num_blue = 0;

        for color in &self.shirts {
            match color {
                ShirtColor::Red => num_red += 1,
                ShirtColor::Blue => num_blue += 1,
            }
        }
        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

// Generic function accepting any closure that implements `Fn(i32) -> i32`
fn apply_twice<F>(f: F, val: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(val))
}

fn main() {
    println!("--- 1. Environment Capture with Option::unwrap_or_else ---");
    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };
    println!("User 1 gets: {:?}", store.giveaway(Some(ShirtColor::Red)));
    println!("User 2 gets: {:?}", store.giveaway(None));

    println!("\n--- 2. Three Ways Closures Capture Variables ---");
    // A. Immutable borrow (`Fn`)
    let list = vec![1, 2, 3];
    let only_borrows = || println!("From immutable closure: {:?}", list);
    println!("Before calling closure: {:?}", list);
    only_borrows();

    // B. Mutable borrow (`FnMut`)
    let mut mut_list = vec![1, 2, 3];
    let mut borrows_mutably = || mut_list.push(7);
    // Note: We CANNOT `println!("{:?}", mut_list)` here while `borrows_mutably` still holds a `&mut` borrow!
    borrows_mutably();
    println!("After mutable closure: {:?}", mut_list);

    // C. Forcing ownership with `move` (required when spawning threads)
    let thread_list = vec![10, 20, 30];
    thread::spawn(move || println!("From spawned thread: {:?}", thread_list))
        .join()
        .unwrap();

    println!("\n--- 3. Passing Closures to Functions (`Fn` Trait Bounds) ---");
    let offset = 5;
    let add_offset = |x| x + offset;
    println!(
        "apply_twice(add_offset, 10) = {}",
        apply_twice(add_offset, 10)
    );
}
