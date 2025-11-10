// PapaMikeeey ATM simulator
// Rust project simulating simple pocket ATM
// Features:
// -> PIN
// -> User options
// -> Deposit and Withdraw
// -> Time stamp for transactions

// Author: Michael Indeku (Papa Mikeeey)
// Date: 11th Nov 2025

use std::{io, thread, time::Duration};

fn main() {
    let mut balance: f32 = 10000.0;
    let pin: i32 = 1990;
    let mut attempts = 0;

    println!("Welcome to PapaMikeeey Pocket ATM!");
    
    loop {
        println!("Please enter your PIN...");
        let mut entered_pin = String::new();
        io::stdin().read_line(&mut entered_pin).expect("Failed to read input");

        match entered_pin.trim().parse::<i32>() {
            Ok (num) if num == pin => {
                println!("Access granted!\n");
                break;
            }
            Ok(_) => {
                attempts += 1;
                println!("Incorrect PIN! {} attempts left\n", 3 - attempts);
            }
            Err(_) => {
                attempts += 1;
                println!("invalid input (numbers only). {} attempts left\n", 3 - attempts );
            }
        }

        if attempts >= 3 {
            println!("Maximum input attempts. Services temporarily withheld for security purposes!");
            println!("Processing");
            io::Write::flush(&mut io::stdout()).unwrap();
            for _ in 0..3 {
                print!(".");
                io::Write::flush(&mut io::stdout()).unwrap();
                thread::sleep(Duration::from_millis(600));
            }
            println!("\n⌛️ Account locked for 24 hours for security related reasons.");
            println!("Please contact customer care. Goodbye!");
            return;
        }

    }

    loop {
        println!("==========================");
        println!("1. 📋 Check balance");
        println!("2. 💰 Deposit money");
        println!("3. 💵 Withdraw money");
        println!("4. 🚪 Exit");
        println!("==========================");
        println!("Enter your choice");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).expect("Failed to read input");

        let choice: i32 = choice.trim().parse().unwrap();

        match choice {
            1 => {
                println!("Your balance is: ${balance}");
            },
            2 => {
                balance = deposit(balance);
            },
            3 => {
                balance = withdraw(balance);
            },
            4 => {
                println!("Thank you for using PapaMikeeey Pocket ATM, your ATM of choice");
                break;
            },
            _ => {
                println!("Invalid choice, please try again!");
            }
            

        }

    }

    fn deposit(mut balance: f32) -> f32 {
        use chrono::Local;


        println!("Enter amount to deposit:");

        let mut amount = String::new();
        io::stdin().read_line(&mut amount).expect("Failed to read input");

         let amount: f32 = match amount.trim().parse() {

            Ok(num) => num,
            Err(_) => {
                println!("⚠️ Invalid entry. Please enter numbers only.");
                return balance;
            }
         };

        balance += amount;

        let now = Local::now();
        println!("Successfully deposited: ${:.2}", amount);
        println!("New balance: ${:.2}", balance);
        println!("Transaction time: {}\n", now.format("%Y-%m-%d %H:%M:%S"));

        return balance

    }

    fn withdraw(mut balance: f32) -> f32 {
        use chrono::Local;


        println!("Enter amount to withdraw:");

        let mut amount = String::new();
        io::stdin().read_line(&mut amount).expect("Failed to read input");
        
        let amount: f32 = match amount.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("⚠️ Invalid entry. Please enter numbers only.");
                return balance;
            }   
        };

        if amount > balance {
            println!("Sorry, you have insufficient funds! Current balance: ${:.2}", balance);
        } else {
            balance -= amount;
            let now = Local::now();
            println!("Withdrawal successful! Amount: ${:.2}", amount);
            println!("Remaining balance: {:.2}", balance);
            println!("Transaction time: {}\n", now.format("%Y-%m-%d %H:%M:%S"));
        }

        return balance

    }
}