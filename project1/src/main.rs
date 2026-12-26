use std::io;


fn main() {
    println!("==============================");
    println!("1: Celsius to Farenheit");
    println!("2: Farenheit to Celsius");
    println!("Type one or two");
    println!("==============================");

    let mut t = String::new();
    io::stdin().read_line(&mut t).unwrap();

    let s : u32 = match t.trim().parse(){
        Ok(num) => num,
        Err(_) =>{
            eprintln!("An error Occured!, Please enter a valid number");
            return;
        }
    };

    match s{
        1 => celsius_to_farenheit(),
        2 => farenheit_to_celsius(),
        _ => {
            println!("Incorrect input please try again");
            return;
        }
    }
}

fn celsius_to_farenheit(){
    let mut input = String::new();
    println!("Enter the temperature to convert");

    io::stdin().read_line(&mut input).unwrap();

    let temp : f64 = match input.trim().parse(){
        Ok(num) => num,
        Err(_) =>{
            eprintln!("An error Occured");
            return;
        },
    };

    let ans : f64 = 9.0*temp/5.0 + 32.0;

    println!("Your Converted Temperature is {ans:.2}");

}

fn farenheit_to_celsius(){
    let mut input = String::new();

    println!("Enter the temperature to convert");

    io::stdin().read_line(&mut input).unwrap();

    let temp : f64 = match input.trim().parse(){
        Ok(num) => num,
        Err(_) =>{
            eprintln!("An error Occured");
            return;
        },
    };

    let ans : f64 = (temp-32.0)*5.0/9.0;

    println!("Your Converted Temperature to Celsius is {ans:.2}");

}
