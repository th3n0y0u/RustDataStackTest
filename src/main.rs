use std::collections::HashSet;
use std::io::{self};
use std::fs::File;
use std::io::BufReader;

#[derive(serde::Deserialize, serde::Serialize, Eq, Hash, PartialEq)]
struct T {
    name: String,
    id: i64,
    ip: i64,
}

fn load_data(file_path: &str) -> Result<HashSet<T>, Box<dyn std::error::Error>> {
    let file: File = File::open(file_path)?;
    let data: HashSet<T> = serde_json::from_reader(BufReader::new(file))?;
    Ok(data)
}

fn convert_new_data(input: String) -> Result<T, Box<dyn std::error::Error>> {
    let mut split_string: Vec<&str> = input.trim().split(',').collect();

    if split_string.len() != 3 {
        return Err((io::Error::new(io::ErrorKind::InvalidData, "expected a name, id, and an ip")).into());
    }
    
    let name: &str = split_string[1];
    if name.is_empty() {
        return Err((io::Error::new(io::ErrorKind::InvalidData, "name cannot be nil")).into());
    } 

    let id: i64 = split_string[1].parse::<i64>().map_err(|_| {io::Error::new(io::ErrorKind::InvalidData, "not a valid id")})?; 
    let ip: i64 = split_string[2].parse::<i64>().map_err(|_| {io::Error::new(io::ErrorKind::InvalidData, "not a valid ip")})?;
    
    Ok(T {
        name: name.to_string(),
        id: id,
        ip: ip,
    })
}

fn save_data(data: &HashSet<T>) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create("data.json")?;
    serde_json::to_writer(&mut file, data)?;
    println!("Data has been saved"); 
    Ok(())
}

fn return_data() {
    let data = load_data("data.json");

    for line in &data {
        println!("name: {}, id = {}, ip = {}", line.name, line.id, line.ip)
    }
}

fn main() {
    println!("Enter name, id, ip: ");
    println!("commands: returndata");
    println!("Check for current data.");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("line reading failed");

    if input == "returndata" {
        return_data();
    }

    let mut data_stack = load_data("data.json").expect("data.json doesn't exist");
    let data = convert_new_data(input).expect("invalid input");
    data_stack.insert(data);
    save_data(&data_stack).expect("failed to save data");
}