use std::fs;

fn count_trees(x: usize, y: usize, trees: &[Vec<i32>]) -> i32 {
    let mut count = 0;
    let length = trees[0].len();

    for i in (x + 1)..length {
        if y + i - x >= length {
            continue;
        }
        if trees[i][y] == 1 && trees[x][y + i - x] == 1 && trees[i][y + i - x] == 1 {
            count += 1;
        }
    }

    count
}

fn count_trees_rotated(x: usize, y: usize, trees: &[Vec<i32>]) -> i32 {
    let mut count = 0;

    let height = trees.len();
    let width = trees[0].len();

    for i in (x + 1)..height {
        for j in (y)..width {
            if trees[i][j] == 1 {
                let dx = i - x;
                let dy = j - y;

                if dy > x || dy > i || dx + j >= width {
                    continue;
                }

                if trees[i - dy][j + dx] == 1 && trees[x - dy][y + dx] == 1 {
                    count += 1;
                }
            }
        }
    }

    count
}

fn main() {
    let input = fs::read_to_string("input/3.txt").expect("could not read file");

    let lines: Vec<&str> = input.lines().collect();

    let height = lines.len();
    let width = lines[0].len();

    println!("{}, {}", width, height);

    let mut trees = vec![vec![0; width]; height];

    for (i, line) in lines.iter().enumerate() {
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                trees[i][j] = 1;
            }
        }
    }

    let mut result = 0;
    let mut result2 = 0;

    for i in 0..height {
        for j in 0..width {
            if trees[i][j] == 1 {
                result += count_trees_rotated(i, j, &trees);
                result2 += count_trees(i, j, &trees);
            }
        }
    }

    println!("{}", result);
    println!("{}", result2);
}
