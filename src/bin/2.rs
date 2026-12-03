use std::fs;

fn main() {
    let input = fs::read_to_string("input/2.txt").expect("could not read file");
    // let input = "vrvbvg";
    let circular_buffer: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut start_idx = 0;
    let mut result: i32 = 0;

    let mut codes: Vec<char> = input.trim().chars().collect();

    codes.sort_by_key(|c| {
        ['r', 'v', 'b', 'g', 'y', 'o']
            .iter()
            .position(|x| x == c)
            .unwrap()
    });

    println!("{:?}", codes);

    for idx in codes.iter() {
        loop {
            start_idx = (start_idx + 1) % circular_buffer.len();
            result += 1;

            if circular_buffer[start_idx] == *idx {
                break;
            }
        }
    }

    println!("Result = {}", result);
}
