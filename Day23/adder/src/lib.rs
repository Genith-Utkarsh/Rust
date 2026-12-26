pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn adds_two(a : i32) -> i32 {
    internal_adder(a)
}

fn internal_adder(a : i32) -> i32 {
    a + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] 
    fn internal() {
        assert_eq!(4, internal_adder(2));  // we able to call private internal_adder
        // child module can access anything from parent module even they are private 
    }

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
    
    #[test]
    fn it_adds_two() {
        assert_eq!(adds_two(2), 4);
    }

    #[test]
    #[ignore]
    fn expensive_operation() {
        // some expensive operation taking too much time 
        // this function test will be ignored in normal test 
        // we can run this operation using --> cargo test -- --ignored 
    }
}

// all test run in parallel in separate thread 
// every test gets its own thread to run 
// if you want to run it serially 
// --->  --test thred    -->  n = 1
