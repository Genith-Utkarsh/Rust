struct User  {
    active : bool,
    username : String ,
    email : String ,
    sign_in_count : u64
    
}

struct Color (u8, u8, u8);
struct Point (u8, u8, u8);


fn main() {
    // struct --> structure
    // -> custom data type 
    // -> lets you group the multiple related values to make meaningful group 
    // -> its kinda like objects

    let user_1 : User  = User {    // order doesnot matter 
        email : String::from("rust.xyz@gmail.com"),
        username : String::from("0xSecre"),
        active : true,
        sign_in_count : 100
    };

    let mut user_2 : User = User {                 // mutable -->now all values are mutable
        username : String::from("soll"),
        email : String::from("hello@gmail.com"),
        active : false ,
        sign_in_count : 1
    };

    // if mutable ---> 1)then entire instance is mutable
    //                 2) rust doesnot allow only certain field mutable 


    // accessing the values 
    println!("Hello my usernam is {}", user_1.username);


    // user_1.active = false     --> wil throw error as it is not mutable

    user_2.username = String::from("naruto");

    let _user_3 = build_user(
        String::from("Clover.xyx"),
        String::from("clover@gmail.com"),
        );
    


    // making struct  using existing struct   

    let user_4  =  User {
        email : String::from("Hello@gmail.com"),
        username : String::from("user__4"),
        active : false ,
        sign_in_count : 0
    };

    let _user_5 = User {
        email : String::from("hello@gmail.com")  ,
        ..user_4    //  username, active, sign_in_count                                                            <-- from this point user4.username is not valid
    };                        // as we moved its ownership 
                                //
    println!("hi i am {}", user_4.email);




    // tuple structs 

    let red = Color(100, 22 ,12);
    let point = Point (40, 53, 11);

    set_bg_color(red);
    arrow_location(point);

    // if we didnot use struct tuple here then 
    // anyone can use  --> arrow_location(red)   // which shoundnot be valid

   
}

fn set_bg_color(color : Color) {
    println!(
        "Setting bg color r= {} g = {} b= {}"
        ,color.0, color.1, color.2
    );
}

fn arrow_location(coord : Point) {
    println!(
        "location of point in space x = {} y= {} z = {}",
        coord.0, coord.1, coord.2
    )
}



fn build_user(username : String, email : String) -> User {
    User {
        username,
        email,
        active : false,
        sign_in_count : 0,
    }
}
