use std::io;


fn main(){
    println!("=============================");
    println!("Welcome to this simple calculator");
    println!("Available Operators are +, - , * , /");
    println!("Enter Your Calculation as follows eg 4 + 3");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("An Error occured please enter the numbers as instructed");

    let token : Vec<&str> = input.trim().split_whitespace().collect();

    if token.len() != 3{
        println!("Incorrect Input Please try again");
        return;
    }

    let num1 : f64 = match token[0].trim().parse(){
        Ok(num) => num,
        Err(_) => {
            eprintln!("An Error Occured, Enter a valid number");
            return;
        }
    };

    let num2 : f64 = match token[2].trim().parse(){
        Ok(num) => num,
        Err(_) => {
            eprintln!("An Error Occured, Enter a valid number");
            return;
        }
    };

    let ans = match token[1]{
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,
        "/" => num1 / num2,
        _ => {
            println!("Invalid Please try again");
            return;
        },
    };


    println!("Your Answer to the equation is {ans:.2}");
}
