fn main() {
    add_numbers(12, 2); // function calling

    // expression vs statements
    // expression --> which something returns value;
    // statements --> doesnot return anything:
}

fn add_numbers(x:i32 , y:i32) -> i32 {
    print("performaing addition of two numbers");
    if x + y == 2 {
        return 2;         // use return keyword for early returns 
    } 

    x + y               // for this return do not specify any semicolon
}
