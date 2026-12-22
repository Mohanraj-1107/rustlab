use std::{cmp::Ordering, io};
use rand::prelude::*;

fn main() {
    println!("From guessing game ...!");
    let secret_number=rand::rng().random_range(1..=100);
    loop{
        
        let mut num=String::new();

        println!("Enter the number...!");

        io::stdin().read_line(&mut num)
                    .expect("Read input failed due to some issue");

        let num:u32=match num.trim().parse() {
            Ok(num)=>num,
            Err(_) => continue
        };

        println!("your guessed {}",num);

        match num.cmp(&secret_number){
            Ordering::Less =>println!("guessed number is too small"),
            Ordering::Greater=>println!("guessed number is too big"),
            Ordering::Equal=>{
                println!("You Won ..!");
                break;
            }
        };
    }
}

// mut - used to mention the mutable objects 