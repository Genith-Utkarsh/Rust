fn main() {
    let s = String::from("Rust");
    takes_ownership(s);   // ownership is passed to param , from now s is not valid as it 
                          // losed its ownership
    
    
    let s1 = gives_ownership();
    println!("value of s is {s1}");  

    let s2 = String::from("lol");
    let s2 = takes_and_gives_ownership(s2);
    println!("value of s2 is {s2}");

    
}


fn takes_ownership(_s: String) {
    println!("value of s is {_s}");
}

fn gives_ownership() -> String {
    let _s = String::from("Hii");
    _s
}

fn takes_and_gives_ownership(_s : String) -> String {
    println!("Value of S is {_s}");
    let _s = String::from("Hello");
    _s
}
