fn main() {
    // Data types 

    // 1) Integers ->
    // unsigned u -> no sign (positive)
    // signed i -> signed (positive or negative)
    
    let a: i32 = -5 ;  // signed --> 32 bites space 
    let b: u8 = 5;   // unsigned --> 8 bites reserved
                     //
    // i8 --> 8 bits --> range -(2^(n-1)) to (2^(n-1) - 1) -->  -128 to 127
    // u8 --> 8 bits --> range --> 0 to 2^(n) - 1 --> 0 to 255


    let c = 255_u8;
    println!("c is {c}");

    let d = 1_00_00_000;
    println!("my one day earning is {d}");

    // overflowing for Integers
    // 1) .wrapping_add();
    // 2) .checked_add();
    // 3) overflowing_add();  --> returns wrapped + bool 
    //          if overflowed --> bool = true  else bool = false

    // example

    let e = 200.wrapping_add(random_number());
    println!("value of e is {e}");

    let d, f = 200.overflowing_add(random_number());
    println!("value of d is {d} and f is {f}");



    // 2) floating
    // f32     f64

    let add_a = 5/2;   // 2.5 --> 2 (whater after decimal will get removed);
    let add_a = 5_f32 / 2_f32   // 2.5


    // 3) boolean
    let bool_a : bool = true;


    // 4) character --> utf8,  single qoute and single character
    let ch = 'U';


    // 5) tuple 
    // fixed
    let some_tup = (100, true, lol);

    let (x, y, z) = some_tup ;  // destructuring
    println!("0th value is {some_tup.0}");
    println!("1st value is {some_tup.1}");
    println!("2nd value is {some_tup.2}");

    let some_a :() = ()  // unit    


    // 6) array 
    // --> elements should be same type
    // --> size is fixed

    let some_array : [i32; 5] = [1, 2, 3, 4, 5];
    let some_array : [i32; 5] = [10; 5];  // -> [10, 10, 10, 10, 10]
                                          //
    
    // accessing elements 
    let array_a = some_array[0];
    println!("0th element of array is {array_a}");

    // if your accessing something out of range --> compilation error
    //  or  runtime error --> rust will panic  --> rust doesnot return any garbage value


}

fn random_number() -> u8 {
    200
}
