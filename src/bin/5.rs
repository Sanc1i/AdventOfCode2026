use std::collections::HashSet;

fn op(num: i32, operation: &str) -> i32 {
    if let Some((from, to)) = operation.split_once("->") {
        return num
            .to_string()
            .replace(from, to)
            .parse::<i32>()
            .unwrap_or(0);
    }

    match operation {
        "oct" => format!("{:o}", num).parse::<i32>().unwrap_or(0),
        "bksp" => num / 10,
        _ => {
            let op_num: i32 = operation
                .trim_start_matches(|c| c == '*' || c == '/')
                .parse()
                .unwrap_or(0);

            if operation.starts_with('*') {
                num * op_num
            } else if operation.starts_with('/') {
                num / op_num
            } else {
                num * 10 + op_num
            }
        }
    }
}

fn solve(input: &str) -> i32 {
    let op_list: Vec<&str> = input
        .split_whitespace()
        .map(|s| s.trim_matches(|c| c == '[' || c == ']'))
        .collect();

    let mut current = vec![0];
    let mut hset = HashSet::new();

    for _ in 0..3 {
        let mut next = Vec::new();

        for &elem in &current {
            for &operation in &op_list {
                let num = op(elem, operation);
                if hset.insert(num) {
                    next.push(num);
                }
            }
        }

        current = next;
    }

    hset.iter().sum()
}

fn solve2(input: &str) -> i32 {
    let op_list: Vec<&str> = input
        .split_whitespace()
        .map(|s| s.trim_matches(|c| c == '[' || c == ']'))
        .collect();

    let mut current = vec![0];
    let mut hset = HashSet::new();

    loop {
        let mut next = Vec::new();

        for &elem in &current {
            for &operation in &op_list {
                let num = op(elem, operation);
                if num <= 9999 && hset.insert(num) {
                    next.push(num);
                }
            }
        }
        if current == next {
            break;
        }
        current = next;
    }

    hset.iter().sum()
}

fn main() {
    let input = std::fs::read_to_string("input/5.txt").expect("could not read file");

    let test = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    println!("Test  = {}", solve2(test));
    println!("Input = {}", solve2(&input));
}
