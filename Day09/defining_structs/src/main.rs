#[derive(debug)]
struct Rectangle {
    height : u32,
    width : u32
}

fn main() {
    let rect1 = Rectangle {
        height : 32,
        width : 100
    };

    let area_of_rect1 = calculate_area(&rect1);   // we are just passing the reference

    println!("area of {:?} is {}", rect1, area_of_rect1);    // :?  =>  debug value
                                                             // :#?  =>  pretty debug
                                                             

    // dbg!(rect)     // we can use this to print struct but it takes ownership
    // --> it is more detailed we can use it without taking ownership also
    // dbg!(&rect)
 }

fn calculate_area(rect : &Rectangle ) -> u32 {
    rect.height * rect.width
}
