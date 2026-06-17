use rand;
use rand::RngExt;

use std::io;
use std::io::{Write, stdout};

fn read_number() -> u64 {
    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
    let guess: u64 = guess
        .lines()
        .next()
        .expect("string does not contain number")
        .parse::<u64>()
        .expect("failed to parse string");
    return guess;
}

fn prompt(prompt: &str) {
    print!("{}", prompt);
    stdout().flush().unwrap();
}

fn main() {
    let mut rng = rand::rng();
    let number: u64 = rng.random_range(..9);
    println!("Guess the number!");
    prompt("Enter your guess: ");
    let mut guess: u64 = read_number();
    println!("You have entered: {guess}");
    while guess != number {
        if guess < number {
            println!("Incorrect guess, number is higher");
        } else {
            println!("Incorrect guess, number is lower");
        }
        prompt("Enter new guess: ");
        guess = read_number();
    }
    if guess == number {
        println!("Congratulations! You've got it right!");
    }
}
