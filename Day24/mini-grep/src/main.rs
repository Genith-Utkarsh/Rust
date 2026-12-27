use std::{env, fs};

fn main() {
    // user arguments --> string filename

    let args : Vec<String> = env::args().collect();      // to make collection of args 
    // first elements in arg ---> PATH TO BINARY---> eg .    ["target/debug/mini-grep"]  

    println!("{:?}", args);    

    // param1 --> query     param2 --> file name 
    let config = Config::new(&args);
    println!("query = {} and filename = {}", config.query, config.filename);

    // reading the contents from the file 
    let contents = fs::read_to_string(config.filename).expect("Something went wrong while reading the file");
                  // --> contents in strings , also returns Result 
                  // if file doesnot exit --> Error , otherwise --> Content in string fmt 
    println!("Content : {contents}");
}

struct Config {
    query : String ,
    filename : String ,
}

impl Config {
    fn new(args : &[String]) -> Config {
        let query = args[1].clone();
        let filename = args[2].clone();
        Config { query, filename }
    }
}

// ideally one function should handle one responsibilty 
/*
fn parse_config(args : &[String]) -> Config {
    let query = args[1].clone();    // &string --> String 
    let filename = args[2].clone(); 

    Config {query, filename}
}
*/
