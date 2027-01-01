use std::io::{self, Read};


fn main(){
    println!("Enter a string to check if it's a plaindrome");


    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("An error occured");

    let clean = clean_string(&input);

    if clean == ""{
        println!("Please enter a valid String");
        return;
    }
   

    let ans : bool = is_palindrome(clean);

    if ans{
        println!("The given input {input} is a palindrome");
    }else{
        println!("The given input {input} is not a plaindrom");
    }

}

fn clean_string(s : &str) -> String{
    let mut ans = String::new();

    for c in s.chars(){
        if c.is_alphabetic(){
            ans.extend(c.to_lowercase());
        }
    }

    return ans;
}

fn is_palindrome(s : String) -> bool{
    let p : Vec<char> = s.chars().collect();
    let mut l : usize = 0;
    let mut r = p.len()-1;

    while l < r{
        if p[l] == p[r]{
            l += 1;
            r -= 1;
            continue;
            
        }else{
            return false;
        }
    }
    return true;
}