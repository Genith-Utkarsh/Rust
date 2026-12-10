fn main() {
    
    let s = String::from("Hello world");
    let result = find_first_space(&s);
   // s.clear();      --> will create a error
    println!("Resut for string {s} is {}", result.len());
    
}

fn find_first_space(input : &String) -> &str {
    let b = input.as_bytes();
    for (i, &item) in b.iter().enumerate() {
        if item == b' ' {
            return &input[0..i]
        }
    }

    &input[..]  // 0 to end
}
