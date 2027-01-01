use std::fs::{self,File};
use std::io::{self,Write};

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Task{
    id: usize,
    description: String,
    completed: bool,
}

fn main(){
    let mut tasks : Vec<Task> = load_task();
    loop{
    println!("==============================");
    println!("Welcome to my CLI TO-DO app");
    println!("==============================");
    println!("What operation would you like to perform");
    println!("1) Add a task");
    println!("2) View Tasks");
    println!("3) Mark tasks completed");
    println!("4) Delete a task");
    println!("5) Exit");





    println!("Enter a number : ");

    let input = user_input();

    match input.trim(){
        "1" => add_task(&mut tasks),
        "2" => view_task(&tasks),
        "3" => mark_complete(&mut tasks),
        "4" => delete_task(&mut tasks),
        "5" => {
            save_tasks(&tasks);
            println!("Tasks need to be done so come back quick");
            return;
        },
        _ => println!("Enter a valid response"),
    }

}
}



fn load_task() -> Vec<Task>{
    match fs::read_to_string("tasks.json"){
        Ok(content) => serde_json::from_str(&content).unwrap_or_else(|_| Vec::new()),
        Err(_) => Vec::new(),
    }
}

fn save_tasks(content : &Vec<Task>){

    let json = serde_json::to_string_pretty(content).expect("Failed to serlialize the content");
    let mut file = File::create("tasks.json").expect("Failed to save tasks");
    file.write_all(json.as_bytes()).expect("Failed to write tasks to file");


}

fn user_input() -> String{
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("An error occured while trying to read input");

    input
}

fn add_task(tasks : &mut Vec<Task>){
    println!("Enter the description of the task");
    let des = user_input();

    let ct = Task{
        id : tasks.len() + 1,
        description : des,
        completed : false,
    };

    tasks.push(ct);
}

fn view_task(tasks : &Vec<Task>){
    if tasks.is_empty(){
        println!("No tasks found");
    }else{
        for task in tasks{
            let status = if task.completed {"✅"} else {"❌"};
            println!("{} - {} : {}", task.id,task.description, status);
        }
    }
}
        

fn mark_complete(tasks : &mut Vec<Task>){
    println!("Enter task ID you just completed");
    let n = user_input();
    if let Ok(id) = n.trim().parse::<usize>(){
        if let Some(task) = tasks.iter_mut().find(|t| t.id == id){
            task.completed = true;
        }else{
            println!("Task not found");
        }
    }else{
        println!("Invalid task ID");
    }
}

fn delete_task(tasks : &mut Vec<Task>){
    println!("Enter task ID you want to remove");
    let n = user_input();
    if let Ok(id) = n.trim().parse::<usize>(){
        if let Some(task) = tasks.iter().position(|t| t.id == id){
            tasks.remove(task);
        }else{
            println!("Task not found");
        }
    }else{
        println!("Invalid task ID");
    }
}