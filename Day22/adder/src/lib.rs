

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[derive(Debug)]
struct Rectangle {
    width : u32,
    height : u32 ,
}

impl Rectangle {
    fn can_hold(&self, other : &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

pub fn add_two(a:i32) -> i32{
    a + 2
}

fn greeting(name : &str) -> String {
    format!("hello")
}


#[cfg(test)]
mod tests {
    use super::*;     //bring it into scope 

    #[test]
    fn large_can_hold_smaller() {
        let smaller = Rectangle {
            height : 2,
            width : 5
        };

        let larger = Rectangle {
            height : 4,
            width : 10,
        };

        assert!(larger.can_hold(&smaller));   // panics when inner becomes false 
    }
    
    #[test]
    fn it_adds_two() {
        assert_eq!(add_two(2), 4);     // compares left and right value 
                                       // in rust there is no distinction bw  left and right
    }

    // custom error message 
    #[test]
    fn greeting_contains_name(){
        let result = greeting("utkarsh");
        assert!(
            result.contains("utkarsh"),
            "greeting doesnot contain name , {}",  // custom message
            result                        // variable for above custom message 
        )
    }

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
    
    #[test]
    fn failing_test() {
        panic!("this is failed test");
    }
}

// test failes when something inside TEST FUNCTION ---> Paniks 
