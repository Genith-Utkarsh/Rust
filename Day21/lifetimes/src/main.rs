fn main() {
    // every referece has lifetime \
    // helps to prevent the dangling referece 
   // let result ;
    //{
   //     let x = 5;
   //     result = &x ;
   // }
    // println!("{result}");     

    let s1 = "0xSecre";
    let result ;
    {
        let s2 = "Learning rust";
        result = longest(&s1, &s2);  // 'static   lifetime --> 
    }                               // referece stored in binary 
    println!("{result}");

    // life time rules 
    // 1) if one parameter -> one lifetime    --> same lifetime for output parameter 
    // 2) if two parameter --> two different lifetime param 
    // 3) if input param is &self --> lifetime of self is assigned to output params

}

fn longest<'a>(x: &'a str , y : &'a str) -> &'a str {    // 'a is shortest lifetime  
    if x.len() > y.len(){
        return x;
    }
    y
}
