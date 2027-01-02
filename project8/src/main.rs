use std::{thread,time::Duration};
use std::io::{self, Write};

fn main(){
    println!("==================================");
    println!("Welcome to this timer");
    println!("==================================");

    let duration = match get_time(){
        Some(val) => val,
        None => {
            println!("Please enter time in format hours minutes seconds 1 20 0 -> 1 hour 20 minutes");
            return;
        }
    };

    start_timer(duration.0,duration.1,duration.2);
    println!("Times up ⌛");
}


fn get_time() -> Option<(u64,u64,u64)>{
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("An error occured while reading");

    let v : Vec<&str> = input.trim().split_whitespace().collect();

    if v.len()!= 3{
        return None;
    }
    let hour = v[0].trim().parse::<u64>().ok()?;
    let min = v[1].trim().parse::<u64>().ok()?;
    let sec = v[2].trim().parse::<u64>().ok()?;

    return Some((hour,min,sec));
}

fn start_timer(h : u64, m :u64, s:u64){
    let total_secs = h*3600 + m * 60 + s;

    for i in (0..total_secs).rev(){
        let hs = i / 3600;
        let ms = (i%3600) / 60;
        let ss = i % 60;
        print!("\rThe current time left is ⏲️  {:02} {:02} {:02}",hs,ms,ss);

        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
    println!();
}