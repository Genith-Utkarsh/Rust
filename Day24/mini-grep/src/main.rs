use std::error::Error;
use std::fs::TryLockError::Error;
use std::{env, fs};
use std::process; 

fn main() {
    // user arguments --> string filename

    let args : Vec<String> = env::args().collect();      // to make collection of args 
    // first elements in arg ---> PATH TO BINARY---> eg .    ["target/debug/mini-grep"]  

    println!("{:?}", args);    

    // param1 --> query     param2 --> file name 
    let config = Config::new(&args).unwrap_or_else(| err | {
        println!("problem parsing arguments {}", err);
        process::exit(1);
    });
    println!("query = {} and filename = {}", config.query, config.filename);

    if let Err(e)  = run(config) {
        println!("application error : {}", e);
        process::exit(1);
    }
   
}

fn run(config : Config) -> Result<(), Box<dyn Error>> {
     // reading the contents from the file 
    let contents = fs::read_to_string(config.filename)?;    // return error automatically
                  // --> contents in strings , also returns Result 
                  // if file doesnot exit --> Error , otherwise --> Content in string fmt 
    println!("Content : {contents}"); 
    Ok(())
}


struct Config {
    query : String ,
    filename : String ,
}

impl Config {
    fn new(args : &[String]) -> Result<Config, &str> {
        if args.len() < 3 {
            return Err("not enough arguments passed..");
        }
        let query = args[1].clone();
        let filename = args[2].clone();

        Ok(Config { query, filename })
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
