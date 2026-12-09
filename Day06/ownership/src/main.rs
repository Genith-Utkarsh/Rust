fn main() {
    // stack vs heap
    // 1) stack --> lifo -> last in first out ---> FIXED SIZE DATA
    //              pushing --> adding data in stack
    //              popping --> removing data from stack
    //
    //2) HEAP --> data whose size might change at runtime
    //          Allocating space            Deallocating space


    // ownership rules 
    // 1) Each value in rust has an owner 
    // 2) There can be one owner at a time (one value --> one owner)
    // 3) if owner goes out of scop,value will be dropped
    

    // string 

    let mut str = String::from("Hello");     // Stored in heap ,   growable
    str.push_str(" World");
    println!("str = {str}");  
    

    // ***   -----> one allocation    ---   one free    <-----
    // when owner goes down allocated memory will be freed
    // example
    {
        let _s = "hii";
    } // end 
      // now we cannot access the s outside its scope as if owner drop its value also drops
    

    // in rust we just have to allocate the value , rust will take care of dellocation/free of
    // memory using something called "drop" , automatically




    // another example

    let mut s1 = "Hii";
    let  s2 = s1;     // copy of s1 , not binded to s1

    s1 = "hello";
    println!("s1 is {s1} and s2 is {s2}");


    // but 

    let  s1 = String::from("Hii");
    let s2 = s1;

    println!("s2 is {s2}");

    // in above example
    // what happens is 
    // 1) Usually we stored data in heap for varible data , for data stored in HEAP
    // we store pointer of that location in STACK 
    //
    // 2) in rust string contains three parts 
    //     a) Pointer   b) length  c) capacity
    //
    // 3) in above exmaple ,   s2 = s1
    // --> it is copying all three fields, not data as copying data in heap is expensive
    //
    // ****** IMP *******
    // --> by above concept it will crete issue of DOUBLE FREE MEMORY issue
    // --> WHERE IF WE ONE VAIBLE GOES OUT OF SCOPE THE RUST COPILER WILL CLEAR ITS MEMORY
    // AND THE SECOND ONE TRYING TO POINTING TO SAME (S2) WILL BE INVALID HERE
    //
    // so to fix these error
    // --> RUST USES --> WHEN    S2 = S1 ;
    // (rust considers  S1 IS NO LONGER VALID, SO FOR RUST ONLY S2 WILL MATTER)
    // 
    //
    // ONE VALUE WILL HAVE ONE OWNER , WHEN S2 = S1 , S1 KINDA "MOVED" HIS OWNERSHIP TO 
    // THE S2 , SO NOW WHAT MATTERS IS S2 AS IT HAS OWNERSHIP OF THAT VALUE
    //
    // ABOVE WE KINDA MAKING SHALLOW COPY OF S1 AS WE ARE NOT COPYING DATA 
    // SO S1 BECAME INVALID
    //
    // BUT IF WE WANT TO MAKE "DEEP COPY"
    
    let s3 = s2.clone();   // we made deep copy , still s2 will be VALID here as we are copying
    // data also, BUT IT IS TOO EXPENSIVE OPERATION SO RUST WONT DO THIS IMPLICITLY 
    
    println!("s3 is {s3} and s2 is {s2}");  



    // ownership and function final example;

    let some_str = String::from("Utkarsh");
    let (some_str, length) = cal_length(some_str);
    println!("length of {some_str} is {length}");
}

fn cal_length(s : String) -> (String , usize) {
    let result = s.len();

    (s, result)
}
