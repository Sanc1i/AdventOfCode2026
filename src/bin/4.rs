use std::collections::HashSet;
use std::fs;

fn shortest_seq(line: &str) -> usize {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();

    for i in 1..=n {
        let mut valid = true;

        for offset in 0..i {
            let subseq: String = chars.iter().skip(offset).step_by(i).collect();

            let seen: HashSet<char> = subseq.chars().filter(|&c| c != '?').collect();

            if seen.len() > 1 {
                valid = false;
                break;
            }
        }

        if valid {
            return i;
        }
    }

    n
}

fn main() {
    let input = fs::read_to_string("input/4.txt").unwrap();

    let mut result = 0;

    for line in input.lines() {
        let seq = shortest_seq(line);
        result += seq;
    }

    let text: String = input.lines().collect();

    println!("{}", result);
    println!("{}", shortest_seq(&text));
}
