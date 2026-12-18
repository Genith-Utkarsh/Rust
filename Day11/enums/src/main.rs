#[derive(Debug)]
enum IpAddrKind {
    V4(u8, u8, u8, u8),     // tuple --> (u8,u8, u8, u8)
    V6(String),
}

//enum Option<T> {         --> included in Prelude 
//    Some(T),            --> its varient also include into prelude so donot need to call usi
//    None,                   using namespace , directly call -->   Some(1)   <-- example
//}

enum Message {       // Possible varients of message but only one can used at a time
    Quit,
    Move { x : i32 , y : i32 },        // like structs
    Write(String),                     // like normal 
    ChangeColor(i32, i32, i32)          // like tuple or tuple struct
}

// if we define above using structs we might have to define using 4 different structs
// and all of it will be of DIFFERENT TYPE 
// here in ENUM  they are posssible varients under type and has SAME TYPE
impl Message {
    fn call(&self) {               // we can also define structs on Enums also
        // -- logic ---
    }
}

fn main() {
    let google_addr = IpAddrKind::V4(192,168,72,0);
    let loopback = IpAddrKind::V6(String::from("::1"));
    
    route(google_addr);
    route(loopback);


    // option enum 
    // --> prebuilt/builtin enum 
    // --> represent a scenario where value --> 1) coule be somthing or  2) nothing
    // --> the point is RUST DOESNOT HAVE NULL FEATURES 
    // --> HANDLING OPTIONAL FETURES (WHOSE VALUE WILL BE NULL IF NOT USED) ALSO IMP
    // eg : struct message { data : String , format : Option<> }

    let op  = Some(1);    // type --> Option<{integer}>   not just integer
    let x = 2;           // integer 
     //  --> we cannot directly add --->    op + x   --> types are different

    let sum = x + op.unwrap_or(0);    // we can use unwrap also but it will panik when the 
                                      // value of op is None
                                      // in such case we are using unwrap_or(value)
                                      
        // if value is none then it puts that value there instead of paniking the program

    println!("sum = {sum}");

}

fn route(ip : IpAddrKind) {
    println!("Routing request tp {:?}", ip);
}
