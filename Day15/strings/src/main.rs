fn main() {
    let mut s1 = String::from("Hii");    // supports utf-8 
    s1.push('A');    // for appending character 
    s1.push_str("  Hello");                

    // concat 
    let s2 = String::from(" myy");
    let s3 = s1 + &s2;     // as add in concat --> fn add(self , &str) -> String 
    println!("{s3}");

    // formating 
    // as we cant use variable inside --> String::from("  {var}");

    let s4 = format!("s3 is {s3}");    // this is not taking ownership of its params

    for b in s4.bytes() {
        println!("{b}");
    }

    for c in s4.chars() {
        println!("{c}");
    }
}
