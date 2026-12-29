use std::error::Error;
use std::{env, fs};


pub fn run(config : Config) -> Result<(), Box<dyn Error>> {
     // reading the contents from the file 
    let contents = fs::read_to_string(config.filename)?;    // return error automatically 
     
    let result = if config.case_sensitive {
        search(&config.query, &contents)
    } else {
        search_case_insensitive(&config.query, &contents)
    };

    for line in result {
        println!("{}", line);
    }
    Ok(())
}


pub struct Config {
    pub query : String ,
    pub filename : String ,
    pub case_sensitive : bool, 
}

impl Config {
    pub fn new(args : &[String]) -> Result<Config, &str> {
        if args.len() < 3 {
            return Err("not enough arguments passed..");
        }
        let query = args[1].clone();
        let filename = args[2].clone();
        let case_sensitive = env::var("CASE_SENSITIVE").is_err();

        Ok(Config { query, filename, case_sensitive })
    }
}

fn search<'a>(query : &str, contents:  &'a str) -> Vec<&'a str> {
    let mut result = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            result.push(line);
        }
    }

    result
}

pub fn search_case_insensitive<'a>(query : &str , contents : &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut result = Vec::new();
    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            result.push(line);
        }
    }

    result
}

 // writing tests 
 
#[cfg(test)]
mod tests {
    use std::vec;

use super::* ;
    
    #[test]
    fn one_result(){
        let query = "duct";
        let contents = "\
         Rust 
Fast , Productive, Safe
Pick Three";

        assert_eq!(vec!["Fast , Productive, Safe"], search(query, contents));
    }


    #[test] 
    fn case_insensitive() {
        let query = "RuSt";
        let contents = "\
         Rust
Fast , Productive, Safe
Pick Three
Trust me";

        assert_eq!(vec!["Rust", "Trust me"], search_case_insensitive(query, contents));

 
    }
}
