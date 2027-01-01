//! # My Crate 
//!
//! `my_crate` is a collection of utilities to make performing certain 
//! calculation more convienient


/// Adds one number to given 
///
/// #Example 
///
/// ```
///  let arg = 5;
///  let answer = my_crate::add_one(5);
///  assert_eq!(6,answer );
///
///
pub fn add_one(x : i32) -> i32 {
    x + 1
}
