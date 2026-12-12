#[derive(debug)]
struct Rectangle {
    height : u32,
    width : u32,
}

// methods vs function
// methods are similar to function but they are defined within the scope of  struct
// first parameter of method is --> &self      type of first parameter -> Self 
//         why &   --> for borrowing , if not used it will take ownership of binded struct

// impl --> implementation --> everything defined under impl is associated with deined type 
// here Rectangle
impl Rectangle {                
    fn calculate_area(&self) -> u32 {         // <-- Method  --> first parameter is &self
       self.height * self.width         // &slef -> acts as this/ points to binded struct
                                                    
    }

    fn can_occupy(&self, other : &Rectangle) -> bool {
        self.height >= other.height && self.width >= other.width
    }

    fn square(side: u32) -> Self {          // associated function -->
                                            // 1) First parameter is not self
        Self {                              // 2) we call this function using ->  ::
            height : side,
            width : side
        }
    }

}

fn main() {
    let rect1 = Rectangle {
        height : 50,
        width : 100
    };

    let rect2 = Rectangle {
        height : 25,
        width : 50
    };

    println!("area of {:?} is {}", rect1, rect1.calculate_area() );
    println!("{} can occupt {} => {} ", rect1, rect2, rect1.can_occupy(&rect2));

    let some_sqr = Rectangle::square(5);
    println!("{:?}", some_sqr);
}
