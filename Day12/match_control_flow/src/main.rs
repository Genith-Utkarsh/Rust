enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter
}

#[derive(Debug)]
enum UsState {
    Alaska,
    Allabama,
    NewYork,
}

fn main() {
    let result_1  = add(10 , None);
    println!("The result for the first addition is {result_1}");
    
    let result_2 = add(10, Some(50));
    println!("The result for the second addition is {result_2}");

    // what if there is many values and you dont want to handle all by WRITING ITS CODE
    let dice_roll = 5;
    match dice_roll {
        3 => println!("You got 50% chance to win"),
        6 => println!("You won"),
        other => println!("Ops ! {other} , Better luck next time")  
            // if you dont want to use other --->     _  => code 
            // and if you dont want to write its code also --->   _  => ()      unit tuple
    }
}

fn add(num1 : i32, num2 : Option<i32>) -> i32 {
    match num2 {
        None => 0,
        Some(data) => num1 + data,
    }
}

fn value_in_cents(coin : Coin) -> u32 {
    match coin {                         // follow all possible cases 
        Coin::Penny => 1,      // arm of match  --> two part  --> 1) pattern  2) CODE 
        Coin::Nickel => 5,     // pattern -> Coin::Nickel       code --> 5
        Coin::Dime => 10,
        Coin::Quarter(state : UsState::Alaska) => {
            println!("Hello from Alaska");
            25
        },
        Coin::Quarter(state : UsState) => {
            println!("Got Q from {:#?}", state);
            25
        }
        Coin::Quarter => {
            println!("This is q");
            25
        },         // for multiline code use --> {}
    }
} 
