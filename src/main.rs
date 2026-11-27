/* This is a guess game created while following                         */
/* the Rust Book's second chapter                                       */

/* Things got out of hand and now my family likes playing this game...  */
/* So now it is on GitHub and I will keep extending it when I can to    */
/* learn more Rust!                                                     */

use std::io;
use std::thread;
use rand;

fn inf_wait() {
    loop {
        thread::park();
    }
}

fn print_intro() {
    println!(r#"
      |\__/,|   (`\
    _.|o o  |_   ) )
  -(((---(((--------
    YOU SEE A CAT!
                "#);
}

fn print_bad() {
    println!(r#"
      |\      _,,,---,,_
     /,`.-'`'    -.  ;-;;,_
     |,--  ) )-,_. ,\ (  `'-'
    '---''(_/--'  `-'\_)
      YOU KILLED THE CAT!
                      "#);
}

fn print_good() {
    println!(r#"
     _._     _,-'""`-._
    (,-.`._,'(       |\`-/|
        `-.-' \ )-`( , o o)
              `-    \`_`"'-
       THE CAT APPROACHES!
                 "#);
}

fn main() {
    println!("\n==========================================");
    print_intro();
    println!("Guess the number! (1-10)");
    println!("You get 3 guesses, so choose wisely.");
    println!("Please input your guess.\nTo quit, guess 99.\n");

    let answerint = rand::random_range(1..10);
    let answer = answerint.to_string();
    let mut guess_count = 0;

    loop { /* main loop, takes user input and checks equal */
        let mut guess       = String::new();
        io::stdin()
            .read_line(&mut guess)
            .unwrap();
        guess = guess.trim().to_string();

        guess_count += 1;
        println!("You entered: {guess}");

        if guess == "99" {
            println!("Exiting...");
            println!("Press ctrl c to close");
            println!("==========================================\n");
            inf_wait();
        } else if guess == answer {
            println!("\nYou guessed CORRECTLY!\nYou win!");
            print_good();
            println!("Press ctrl c to close");
            println!("Or, enter 99 to play again!");
            println!("==========================================\n");
            loop {
                let mut retryguess = String::new();
                io::stdin()
                    .read_line(&mut retryguess)
                    .unwrap();
                retryguess = retryguess.trim().to_string();
                if retryguess == "99" {
                    main(); /* recurse to play the game again. */
                }
            }
        } else if guess_count > 2 {
            println!("\nYou ran out of guesses!\nYou lose!");
            print_bad();
            println!("Press ctrl c to close");
            println!("Or, enter 99 to try again!");
            println!("==========================================\n");
            loop {
                let mut retryguess = String::new();
                io::stdin()
                    .read_line(&mut retryguess)
                    .unwrap();
                retryguess = retryguess.trim().to_string();
                if retryguess == "99" {
                    main(); /* recurse to play the game again. */
                }
            }
        } else {
            println!("You guessed wrong... try again.");
        }
    }
}
