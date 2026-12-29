//BMI formula = Weight(kg)/Height(m^2);

use std::io::{self,Read};


fn main(){
    println!("========================================");
    println!("Welcome to this BMI calculator");
    println!("========================================");
    println!("Please Enter you weight in KGs");

    let mut t = String::new();

    io::stdin().read_line(&mut t).expect("An error occured");

    let weight = match t.trim().parse::<f64>(){
        Ok(num) => num,
        Err(_) => {
            eprintln!("An error occured while trying to parse");
            return;
        },
    };

    println!("Please enter you Height in meters");

    let mut t = String::new();

    io::stdin().read_line(&mut t).expect("An error occured");

    let height = match t.trim().parse::<f64>(){
        Ok(num) => num,
        Err(_) => {
            eprintln!("An error occured while trying to parse");
            return;
        },
    };

    let bmi = calculate_bmi(weight, height);

    println!("Your current BMI is {:.2}", bmi);
}

fn calculate_bmi(w : f64, h :f64) -> f64{
    w/(h*h)
}
 