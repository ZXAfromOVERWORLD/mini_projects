use std::io;

fn main(){
    println!("===================================");
    println!("Welcome to prime number checker");
    println!("===================================");

    let number = match user_input(){
        Some(value) => value,
        None => {
            println!("There was an error while trying to read input");
            return;
        }
    };

    if number <= 1{
        println!("Please enter a number higher than 1");
        return;
    }

    let ans : bool = is_prime(number);

    if ans{
        println!("The given number is prime");
    }else{
        println!("The given number is not prime");
    }
}

fn user_input() -> Option<u32>{
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("Error Occured");

    match input.trim().parse::<u32>(){
        Ok(val) => Some(val),
        Err(_) => None,
    }
}


fn is_prime(n :u32) -> bool{

    for i in 2..{
        if i > n/i{
            return true;
        }
        if n%i == 0 {
            return false;
        }
    }

    return true;

}