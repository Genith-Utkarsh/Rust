use std::env;
use std::process;

use mini_grep::Config;

fn main() {
    // user arguments --> string filename

    let args : Vec<String> = env::args().collect();      // to make collection of args 
    // first elements in arg ---> PATH TO BINARY---> eg .    ["target/debug/mini-grep"]  

    println!("{:?}", args);    

    // param1 --> query     param2 --> file name 
    let config = Config::new(&args).unwrap_or_else(| err | {
        eprintln!("problem parsing arguments {}", err);
        process::exit(1);
    });
    println!("query = {} and filename = {}", config.query, config.filename);

    if let Err(e)  = mini_grep::run(config) {
        eprintln!("application error : {}", e);
        process::exit(1);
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
