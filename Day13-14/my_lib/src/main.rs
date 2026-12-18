use crate::garden::vegetables::Asparagus;
mod garden;  // garden module 
              // copiler will look for two files 
              // 1) src/garden.rs (preferred)        2) src/garden/mod.rs

fn main() {
    let a = Asparagus::TypeA;
}
