use std::env;
use std::fs::File;

use std::io::{self, Read};

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() != 2{
        println!("Usage incorrect :  cargo run <file_path>");
        return;
    }

    let file_path = &args[1];

    println!("Reading file, {}", file_path);

    let mut file = match File::open(file_path){
        Ok(file) => file,
        Err(_) => {
            eprintln!("An error occured while reading the file");
            return;
        },
    };
    let mut contents = String::new();
    if let Err(err) = file.read_to_string(&mut contents){
        println!("Error while reading the file, {}",err);
        return;
    }

    let word_count = count_words(&contents);

    println!("The number of words in the file is {}", word_count);

}

fn count_words(text : &str) -> i64{
    text.split_whitespace().count() as i64
}