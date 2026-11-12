// PRACTICE TEST: Fix the compiler errors in this file.
// RULE: Do not change the variable names. Only add or modify keywords.

fn main() {
    // Task 1: Make this reassignment compile.
    let mut score = 50;
    println!("Initial score is:{}", score);
    score = 100;
    println!("Final score is: {}", score);

    // Task 2: Fix the constant declaration. It is missing two crucial things.
    const MAX_PLAYERS: u32 = 10;
    println!("Max players allowed: {}", MAX_PLAYERS);

    // Task 3: Use shadowing to convert this string into an integer length.
    // You are NOT allowed to use `mut` for this task.
    let guess = "forty-two";
    let guess = guess.len();
    println!("The length of the guess is: {}", guess);
}
