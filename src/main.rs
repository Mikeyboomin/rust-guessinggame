use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
        loop {
            println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    let mut guess_counter = 0;

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        guess_counter += 1;

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                println!("You guessed: {} times", guess_counter);
                break;
            }
        }
    }

    println!("Do you want to replay?");
    println!("Enter 1 to replay, any other key to exit");

        let mut replay = String::new();
        let quit = 0;

        io::stdin()
            .read_line(&mut replay)
            .expect("Failed to read line");

        let replay: u32 = match replay.trim().parse() {
            Ok(num) => num,
            Err(_) =>  break,
        };

        match quit.cmp(&replay) {
            Ordering::Less => continue,
            Ordering::Greater => break,
            Ordering::Equal => break,
        }


}

    
}