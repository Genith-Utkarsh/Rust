use std::{cell, vec};

#[derive(Debug)]
enum SpreadSheet {
    Int(i32),
    Float(f64),
    Text(String),
} 



fn main() {
    let mut v1 = Vec::new();    // initialising the vector 
    
    v1.push(1);
    v1.push(2);
    v1.push(3);

    println!("vector : {:#?}", v1);

    // if you want to initialise the vector with some initial value  
    let v2 = vec![1, 2, 3, 4, 5];
    println!("vector 2 is {:#?}" ,v2);

    // accessing the elements 
    let ele1 = &v2[0];
    println!("first element of vector is {ele1}");   

    // but the program will panic when the index accessing is out of range 

    let ele2 = match v2.get(4) {       // .get returns    Option 
        Some(num) => num ,
        None => {
            println!("Index out of range");
            &-1
        }
    };

    println!("fifth elements of vector is {ele2}");



    // iterating over vector 
    let mut v3 = vec![1, 2, 3, 4, 5];
    for i in &mut v3 {
        println!("{i}");
        *i *= 2;
    }; 

    println!("vector3 is {:#?}", v3);


    // the issue with vector is it can hold one type of values only 
    // for custom types we can use enums  
    //
    
    let cells  : Vec<SpreadSheet>= vec![
        SpreadSheet::Int(12),
        SpreadSheet::Float(2.0),
        SpreadSheet::Text(String::from("Hii")),
        SpreadSheet::Int(200)
    ];

    println!("my SpreadSheet vector looks like {:#?}", cells);

    
}
