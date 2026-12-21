fn main() {
    // errors 
    // 1) recoverable error  --> doesnot crash program
    // 2) unrecoverable error ---> paniks the program 
    //
    // rust doesnot not have expection 
    //
    // instad it has   
    // Result<T,E>      for reacoverable errors 
    // panic!("");     which stops the program in case of unrecoverable errors 

    // eg --> accessing index out of bound will panic the program 

    println!("Start");

    panic!("This is panic");   // crashes the program

    //println!("This is end of program");    // unreachable code as it came after program paniked
}
