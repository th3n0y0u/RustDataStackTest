use std::collections::HashSet;
use std::io;

struct T {
    name: String,
    id: i64,
    ip: i64,
}

fn saveData(input: &str) {
    for (i, matched) in match input.match_indices(",") {
        _ => {},
    }
}

fn returnData() -> T {
    T {
        name: String::new(),
        id: 0,
        ip: 0,
    }
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    saveData(&input);

    let mut data_stack: HashSet<T> = HashSet::new();
    let data = returnData();
    data_stack.insert(data);
}