use rand::Rng;
use std::io;

fn main() {
    println!("Hello, world!");
    //Press a button and put your name in the console
    println!("What is your name?");
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let name = name.trim();
    let secret_number = random_number();
    println!("Hello, {name}, this is a random number: {secret_number}");
}

fn random_number() -> i32 {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    secret_number
}
