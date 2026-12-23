use rand::rng;
use rand::seq::SliceRandom;
fn main() {
    let mut my_rad = rng();
    let mut candies = vec![
        "🍬", "🍭", "🍫", "🍪", "🍩", "🍦", "🍧", "🍨", "🍮", "🍯",
    ];
    candies.shuffle(&mut my_rad);
    print!("Randomized candies: {:?} ", candies);
}