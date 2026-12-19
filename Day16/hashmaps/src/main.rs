use std::collections::HashMap;

fn main() {
    let mut  scores = HashMap::new();
    let yellow_team = String::from("yellow");
    let red_team = String::from("red_team");

    scores.insert(yellow_team, 1);   // takes ownership --> here of yellow_team
    scores.insert(red_team, 2);

    let score = scores.get(&String::from("yellow")).copied().unwrap_or(0);
    println!("scors is {score}"); 


    // iterating 
    for(key, value) in &scores {
        println!("{key} = {value}");
    }
    
    // overwriting the values 
    scores.insert(String::from("yello"), 40);    // just use same key 
    

    // ADD key and value if not already present in hashmaps 
    scores.entry(String::from("red")).or_insert(50);

    
    let text = "hello world amazing world";

    let mut map = HashMap::new();

    for i in text.split_whitespace() {
        let count = map.entry(i).or_insert(0);
        *count += 1;
    }

    for(key, value) in &map {
        println!("{key} => {value}");
    }



}
