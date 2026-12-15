fn main() {
    let config_max = Some(5_u8);
    // if we use match we have to unnecessarily handle None too 
    // match config_max {
    // Some(max) => println!("max is {max}");,
    // None => ()
    // }

    if let Some(max) = config_max {
        println!("Max is {max}");
    } // if you want to handle none then use else 
}

