use std::collections::HashMap;
use std::io;

fn main() {
    let mut contacts : HashMap<String, String> = HashMap::new();

    loop {
        // menu option 
        println!("
            === Contact Book ===\n
            1) Add Contacts\n
            2) Search Contact\n 
            3) Update Contact\n 
            4) Delete Contact\n 
            5) Display All Contacts\n 
            6) Exit 
            "); 

        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).expect("Cant able to read line..");

        match user_input.trim() {
            "1" => add_contact(&mut contacts),
            "2" => search_contact(&contacts),
            "3" => update_contact(&mut contacts),
            "4" => delete_contact(&mut contacts) ,
            "5" => display_contacts(&contacts),
            "6" => {
                println!("Exiting..");
                break;
            },
            _ => println!("Please enter valid option"),
        }
}
}

fn add_contact(contacts: &mut HashMap<String, String>) {
    // user name
    let mut user_name = String::new();
    io::stdin().read_line(&mut user_name).expect("cant able to read line");
    let user_name = user_name.trim();

    // phone number 
    let mut phone_no = String::new();
    io::stdin().read_line(&mut phone_no).expect("cant able to read line");
    let phone_no = phone_no.trim();

    contacts.insert(user_name, phone_no);
    
    println!("Contact added successfully");
    
    

}

fn search_contact(contacts: &HashMap<String, String>) {
   let mut user_input = String::new();
   io::stdin().read_line(&mut user_input).expect("cant able to read line");
   let user_input = user_input.trim();

   let contact = contacts.get(&user_input).copied().unwrap_or(String::from("0"));
   if contact == "0" {
       println!("No contact found");
       return 
   }

   println!("Contact found for {user_input}: {contact}");
}

fn update_contact(contacts: &mut HashMap<String, String>) {
    let mut user_name = String::new();
    println!("Enter name to update contact : ");
    io::stdin().read_line(&mut user_name).expect("cant read line");
    let user_name = user_name.trim();
    

    println!("Enter contact : ");
    let mut updated_contact = String::new();
    io::stdin().read_line(&mut updated_contact).expect("cant able to read line");
    let updated_contact = user_contact.trim();

    contacts.insert(user_name, updated_contact );
    println!("Contact updated successfully ");


}

fn delete_contact(contacts: &mut HashMap<String, String>){
    let mut user_name = String::new();
    println!("Enter name to update contact : ");
    io::stdin().read_line(&mut user_name).expect("cant read line");
    let user_name = user_name.trim();
    
    let removed = contacts.remove(user_name);
    println!("Removed the contact");
    
}

fn display_contacts(contacts: &HashMap<String, String>) {
    for (key, value) in contacts {
        println!("{key} => {value}");
    }
}
