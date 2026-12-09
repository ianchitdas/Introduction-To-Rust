// Save this file as `main.rs`
// Run with `cargo run` (in a Cargo project) or `rustc main.rs && ./main`

// 1. Constants (always immutable, must specify a type, use SCREAMING_SNAKE_CASE)
const MAX_LIVES: u8 = 3;

fn main() {
    // 2. Immutable variables (default in Rust)
    let player_name = "Alex";
    println!("Player: {}", player_name);
    println!("Max lives: {}", MAX_LIVES);

    // 3. Mutable variables (`mut` allows changing the value later)
    let mut score = 0;
    println!("Starting score: {}", score);
    score += 50;
    println!("Updated score: {}", score);

    // 4. Explicit type annotations
    let health: f64 = 98.5;
    let is_active: bool = true;
    let grade: char = 'A';
    println!("Health: {}, Active: {}, Grade: {}", health, is_active, grade);

    // 5. Shadowing (redeclaring with `let` to transform value or change type)
    let input = "42"; // &str (text)
    let input: i32 = input.parse().expect("Not a number"); // shadowed as an integer
    println!("Parsed number doubled: {}", input * 2);

    // 6. Compound types (Tuples and Arrays)
    let coordinates: (i32, i32) = (10, 20);
    let (x, y) = coordinates; // destructuring a tuple
    println!("Coordinates: x = {}, y = {}", x, y);

    let levels =;
    println!("First level: {}", levels[0]);

    // 7. Dynamic collections (String and Vec)
    let mut greeting = String::from("Hello");
    greeting.push_str(", Rust!");
    println!("{}", greeting);

    let mut inventory = vec!["Sword", "Shield"];
    inventory.push("Potion");
    println!("Inventory: {:?}", inventory);
}
