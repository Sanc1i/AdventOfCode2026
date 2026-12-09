fn extend_seed(seed: &str, start: usize, length: usize) -> String {
    let mut new_seed = seed.to_string();
    let mut idx = 1;

    while new_seed.len() <= start + length {
        let end = (idx * 2 - 1).min(new_seed.len());

        let add: String = new_seed[(idx - 1)..end].chars().rev().collect();

        new_seed.push_str(&add);
        idx += 1;
    }

    new_seed
}

fn main() {
    let seed = "abcde";
    let (start, length) = (60 + 100000000000000, 16);

    let mut i = 0;
    let mut num = seed.len();

    loop {
        if num > start + length {
            println!("{}, {}", num, i);
            break;
        }

        i += 1;
        num += i;
    }

    let extended = extend_seed(seed, i - 1, i);

    let idx = seed.len() + (i - 2) * (i - 1) / 2;

    let last: String = extended[(i - 1)..(i * 2 - 1)].chars().rev().collect();

    let beforelast: String = extended[(i - 2)..((i - 1) * 2 - 1)].chars().rev().collect();

    let combined = beforelast + &last;

    let code = &combined[(start - idx - 1)..(start - idx + length - 1)];

    println!("{}", code);
}
