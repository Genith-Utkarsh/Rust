// all the files in the test directory are the tests 
// if you want to run just intergration_tests then 
// --> cargo test --tets intergration_tests

use adder;

#[test]
fn it_adds_two() {
    assert_eq!(4, adder::adds_two(2))
}
