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
    

}

fn random_number() -> u8 {
    200
}
