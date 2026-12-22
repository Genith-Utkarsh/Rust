#![allow(unused_variables, clippy::all)]
#![allow(warnings)]
use std::vec;


struct Point<T, U> {
    x : T, 
    y : U , 
}

impl<T, U> Point<T, U> {
    fn new(x : T, y : U) -> Self {
        Self {
            x ,
            y
        }
    }
}

fn main() {
    let list1 = vec![1, 2, 3 ,4];
    let list2 = vec![1.0, 2.0, 3.1, 5.4];
    let result = larget(&list1);
    println!("Largest item is {result}");

    // struct 
    let point1 = Point {
        x : 1,
        y : 2,
    };

    let point_a = Point::new(1, 2);
}

fn larget<T: std::cmp::PartialOrd>(list : &[T]) -> &T {    // narrowing down the types 
    let mut result = &list[0];

    for item in list {
        if item >= result {
            result = item ;
        }
    }

    result
}
