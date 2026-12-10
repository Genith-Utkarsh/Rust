fn main() {
    let mut s  = String::from("Hello");
    s.push_str(" World");  // we can do this operation as we have ownership of it 
    
    let r1 = &s;
    let length = cal_length(r1);   // <-- only giving reference 
    println!("Length of {s} is {length}");  

    append_welcome(&mut s);
    println!("s is {s}"); 

    // problem with giving mutable refernces
    // 1) we can give many normal refernces to variables 
    // 2) when we give mutable refernce then we cannot give further normal refernce and mutable
    //    refernce to that variable 
    //
    // but wait we can see in above example i used the normal refernce also 
    // the mutable refernce also 
    // so the things is it depends on the scope of normal refernce 
    // as the i used the mutable ref afer the immutable ref scope ended so my mutable 
    // ref wont interfere with the immutable ref so thats perfectly valid
    //      
    //cal_length(r1);   <--- will create a problem
}

fn cal_length(s: &String) -> usize {     // borrowing and refernces
    let result = s.len();            
    result
}

fn change_str(s: &mut String) {
    s.push_str(" World");    // <-- By default refernce strings are immuatble
                             // as it doesnot have the actual ownership of that value
                             // so we cannot perform this operation just by referncing
}


// mutable reference 

fn append_welcome(s: &mut String) {
    s.push_str(" Welcome");
}


// dangling refernce 

fn dangle() -> &String {
    let s = String::from("Hiiii");     
    let ref_to_s  = &s; 
    ref_to_s     // it will return dangling refernce (the refernce which is no valid)
                 // as the scope of s is ended here so it will kinda freed so accessing it 
                 // again will have no valid location
}

// so solution is moving out ownership so that even if the scope ended the ownership 
// will retain

fn no_dangle() -> String {
    let s = String::from("Hello");
    s
}
