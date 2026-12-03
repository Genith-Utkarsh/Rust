// variables vs constants

fn main() {
    // Creating a variables -> value can vary
    // 1) Let  --> 1) binded with local scope 
    let moon : i32 = 1;  // by default mutable --> value cant be changed later
                         
    // creating mutable variable 
    let mut age = 21;
    age = 22;

    println!("My age is {age}");

    // constants --> 1) usually written in UpperCase
    //               2) Always Immutable
    //               3) Type annotable is must
    //               4) Can be declared in global/any scope


    const ONE_HOUR : u32 = 60 * 60 ;
    const X : u32 = 3;
    const TIME : u32 = X * ONE_HOUR ;    // X's value mustnot be dynamic



    // Shadowing
    let apples : i32 = 32;
    println!("apples is {apples}");
    let apples = apples + 10;   
    println!("apples is {apples}");

    let apples : bool = true ;      // we can change the type also with Shadowing
    println!("apples is {apples}");



}
