use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("input/1.txt").expect("could not read file");

    let mut counts: HashMap<i32, i32> = HashMap::new();
    for line in input.lines() {
        let num: i32 = line.parse().unwrap();
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let mut result: i32 = 1;
    for (key, value) in sorted.iter().take(3) {
        result *= *key;
        println!("Number: {}, Count: {}", key, value);
    }
    println!("Result = {}", result);

    result = 1;
    sorted.sort_by(|a, b| a.1.cmp(b.1));
    for (key, value) in sorted.iter().take(3) {
        result *= *key;
        println!("Number: {}, Count: {}", key, value);
    }
    println!("Result = {}", result);
}
