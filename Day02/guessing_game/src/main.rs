use std::{cmp::Ordering, io};

fn main() {
    // random number
    let random_number = rand::random_range(1..=100);

    loop {
    let mut guess = String::new();
    println!("Please guess a number (1-100) : ");
    io::stdin().read_line(&mut guess).expect("Cant read the guess");    // apends , not overwrites

    // parse
    let guess : u32 = match guess.trim().parse() {    // shadowing
        Ok(num) => num,
        Err(_) => {
            print!("Please enter valid number");
            continue;
        }
    };

    // handle all the possibilites
    match guess.cmp(&random_number) {
        Ordering::Equal => {
            println!("You guessed it correct !!");
            break;
        },
        Ordering::Greater => println!("Too big"),
        Ordering::Less => println!("Too small")
    };

    }


}
