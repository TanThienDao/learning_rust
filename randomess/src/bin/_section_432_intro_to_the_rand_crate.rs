use rand::random;

fn main() {
    // Generate a random float between 0.0 and 1.0
    let random_float = random::<f32>();
    println!("Random float: {}", random_float * 100.0);
    let random_int = rand::random::<u8>();
    println!("Random integer u8: {}", random_int);
    let random_int = random::<u32>();
    println!("Random integer u32: {}", random_int);
}
