use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {

    let mut has_quit: bool = false;

    // Handles the main game loop
    loop {
        // Handles choosing the difficulty
        println!("\nGuess the number!");

        println!("You have three modes to choose from (You have 10 attempts to guess the number in each difficulty):\n
            1) Easy (1-20)\n
            2) Intermediate (1-50)\n
            3) Hard (1-100)\n"
            );

        println!("Please input the difficulty as a number:");
        
        let mut difficulty = String::new();

        io::stdin()
            .read_line(&mut difficulty)
            .expect("Failed to read line.");
        // Ends the program if the user quits
        if difficulty.trim() == "q" || difficulty.trim() == "quit" {
            break;
        }

        let difficulty: u32 = match difficulty.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid difficulty!");
                continue;
            }, 
        };

        let max_guess: u32 = match difficulty {
            1 => 20,
            2 => 50,
            3 => 100,
            _ => {
                println!("Please enter a valid difficulty!");
                continue;
            },
        };

        let secret_number = rand::thread_rng().gen_range(1..=max_guess);
        let mut tries_left: u32 = 10;
    
        loop {
            if tries_left > 0 { 
                let mut guess = String::new();
                    
                println!("Please input your guess. ({tries_left} tries remaining)");
                
                io::stdin()
                    .read_line(&mut guess)
                    .expect("Failed to read line.");

                if guess.trim() == "q" || guess.trim() == "quit" {
                    has_quit = true;
                    break;
                }

                let guess: u32 = match guess.trim().parse() {
                    Ok(num) => num,
                    Err(_) => continue,
                };

                println!("You guessed: {guess}");

                match guess.cmp(&secret_number) {
                    Ordering::Less => println!("Too small!"),
                    Ordering::Greater => println!("Too big!"),
                    Ordering::Equal => {
                        println!("You win!");
                        break;
                    },
                }
                tries_left -= 1;
            } else {
                println!("You lose! The number was: {secret_number}");
                break;
            }
        }
        
        if !has_quit {

        // Handles playing again
            loop {
                println!("Would you like to play again [y/n]?");

                let mut answer = String::new();

                match io::stdin().read_line(&mut answer) {
                    Ok(val) => val,
                    Err(_) => continue,
                };

                match answer.trim() {
                    "y" => break,
                    "n" => {
                        has_quit = true;
                        break;
                    },
                    _ => continue,
                }
            }
        }
        
        // Quits the program if the user has decided they want to quit
        if has_quit {
            break;
        }
    }
}

