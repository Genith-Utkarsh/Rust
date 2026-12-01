use std::{cmp::Ordering, io};

fn main() {
   println!("Number guessing game");

   let secret_number = rand::random_range(1..=100);
   println!("Secret number {secret_number}");

   println!("Please guess a number (between 1 to 100) : ");

   let mut guess = String::new();
    
   io::stdin().read_line(&mut guess).expect("Failed to read user input");

   let guess : u32 = guess.trim().parse().expect("Failed to parse");

   println!("You guess {guess}");

   match guess.cmp(&secret_number) {
       Ordering::Equal => println!("You won"),
       Ordering::Less => println!("Too less"),
       Ordering::Greater => println!("Too big")
   }


}
