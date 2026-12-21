use core::error;
use std::{fs::File, io::{self, Read}};

fn main() {
   // Result<T,E> { OK(T), Err(E)}       -- it is enum 
   // T --> type of value returned in success case 
   // E --> type of error returned in error case 
   
    let r = match divide(4, 0) {
        Ok(num) => num ,
        Err(err) => {
            println!("Err {err}");
            -1
        }
    };

    println!("R is {r}");

    let greeting_file_result = File::open("hello.txt");       // returns result
    let greeting_file = match greeting_file_result {
        Ok(file) => file ,
        Err(error) => match error.kind() {
            std::io::ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(file) => file ,
                Err(error) => panic!("Error creating the file {error:?}")
            },
            _ => {
                panic!("Something went wrong {error:?}")
            },
        }
    }; 
    
    println!("greetings = {greeting_file:?}");
}

fn divide(x:i32 , y:i32) -> Result<i32, String> {
    if y == 0 {
        return Err(String::from("Please do not divide by zero"));
    }

    Ok(x/y)
}

fn read_username() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;   // ? means if error comes it will 
    let mut username = String::new();                   // return error automatically
    username_file.read_to_string(&mut username)?;
    Ok(username)
}    
