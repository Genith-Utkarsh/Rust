fn main() {
    let num = 5;

    if num % 2 == 0 {
        println!("{num} is even");
    } else {
        println!("{num} is odd");
    }


    // if  x {}          x --> expression that should return BOOLEAN

    let y = if num == 5 { 10 } else {20};
    println!("Value of y is {y}");


    // loops 
    let mut number = 0;
    loop {
        println!("Value of number is {number}");

        if x == 5 {
            continue;
        } 
        if x == 10 {
            break;
        }

        
        number += 1;


    }


    // returning value using loop
    let mut count = 0;
    let some_x = loop {
        if count == 5 {
            break 5;
        } 

        count += 1;
    };


    // while loop 

    count = 5;

    while count != 0 {
        println!("Count is {count}");
        count = count - 1;
    }



    // for 
    let arr = [ 1, 2, 3, 4, 5];
    for index in arr {
        println!("{index} of arr has value {arr[index]}");
    }

    for x in 1..=10 {
        println!("{x}");
    }
}
