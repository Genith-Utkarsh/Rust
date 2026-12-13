use std::{io};

#[derive(Debug)]
struct Wallet {             // wallet
    username : String,
    wallet_id : String,
    balance : u64,
    active_status : bool,
}



impl Wallet {
    fn create_wallet(id: &mut u64) -> Self {
        *id += 1;
    
        Self {              // learn --> String and string is different
            username : String::from("phantom_bank_{id}"),
            wallet_id : String::from("{id}") ,
            balance : 1000,
            active_status : true
        }
    }

    fn display_wallet_details(&self) {
        println!("Wallet details : {:#?}", self);
    }

    fn deposit(&mut self, amount : u64) {
        self.balance += amount;
        
    }

    fn withdraw(&mut self, amount : u64) {
        if amount > self.balance {
            println!("Insufficient balance : {}", self.balance);    
        } else {
            self.balance -= amount;
            println!("amount successfully withdrawn");
        }

    }

    fn transfer(&mut self , other : &mut Self, amount : u64) {
        if amount > self.balance {
            println!("Insufficient balance : {}", self.balance);
        } else {
            self.balance -= amount;
            other.balance += amount;
            println!("Transfer successfull, {} to {} of {}", self.username, other.username, amount);
        }
    }
}

fn main() {
    let mut wallet_id = 0;
    
    loop {
        println!("Choose option : \n1)Create wallet 
            \n2)Display Wallet Details
            \n3)Deposit funds
            \n4)Withdraw funds
            \n5)Tranfer funds
            \n6)Exit");

        let mut user_option = String::new();
        io::stdin().read_line(&mut user_option).expect("cant able to read line");

       // let user_option = match user_option.trim().parse(){
       //     Ok(num) => num, 
       //     Err(_) => {
        //        println!("please enter valid option");
        //        continue;
       //     }
       // }

       // if user_option <= 0 || user_option > 6 {
       //     println!("Please enter valid option : ");
       //     continue;
       // }
       //

        // two sample wallets :
        let mut  wallet_1  = Wallet::create_wallet(&mut wallet_id) ;
        let mut my_wallet ;   // <-- User owned wallet
        
        match user_option.trim() {
            "1" => {
                my_wallet = Wallet::create_wallet(&mut wallet_id);
            },
            "2" => {
                my_wallet.display_wallet_details();
            },
            "3" => {
                println!("Please specify amount to deposit");
                let amount = give_amount();

                my_wallet.deposit(amount);
            },
            "4" => {
                println!("Please specify amount to withdraw : ");
                let amount  = give_amount();
                my_wallet.withdraw(amount); 
            },
            "5" => {
                println!("Please specify amount to transfer : (sample wallet is selected by default) : ");
                let amount = give_amount();

                my_wallet.transfer(&mut wallet_1, amount);

            },

            "6" => {
                println!("Exiting..");
                break;
            },
            
            _ => println!("Please enter valid option") , 
       }
        
    }
}

fn give_amount() -> u64 {
    let mut  amount = String::new();
    io::stdin().read_line(&mut amount).expect("cant able to read line");

    let amount  = match amount.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("please enter valid amount : ");
        }
    };

    amount.try_into().unwrap()
}
