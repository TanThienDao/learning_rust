//! Struct ThreadEng
//! is a random number generator
//! product a sequence of numbers that approximates the properties of random numbers.
use rand::{rng, RngExt};
fn main() {
    let mut my_rng = rng();
    let random_float = my_rng.random::<f64>();
    println!("Random float: {}", random_float);

    let random_integers = (0..10).map(|_| my_rng.random::<i8>()).collect::<Vec<i8>>();
    println!("Random integers: {:?}", random_integers);

    // Generate a random number within a specific range (e.g., 29 to 52)
    let random_number: i32 = my_rng.random_range(29..52);
    println!("Random number in range 29 to 52: {}", random_number);

    // Generate a random boolean value by percentage (e.g., 50% chance of true)
    let random_bool = my_rng.random_bool(0.5);
    println!("Random boolean: {}", random_bool);

    // Generate a random ratio between 1 and 2
    let random_ratio = my_rng.random_ratio(1, 2);
    println!("Random ratio: {}", random_ratio);
}