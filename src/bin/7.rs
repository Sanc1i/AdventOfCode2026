use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

enum Equation {
    Offset {
        target: String,
        from: String,
        d: Point,
    },
    Between {
        mid: String,
        a: String,
        b: String,
    },
}

impl Equation {
    fn linear(&self) -> (Vec<(&str, f64)>, Point) {
        match self {
            Equation::Offset { target, from, d } => {
                (vec![(target.as_str(), 1.0), (from.as_str(), -1.0)], *d)
            }
            Equation::Between { mid, a, b } => (
                vec![(mid.as_str(), 2.0), (a.as_str(), -1.0), (b.as_str(), -1.0)],
                Point { x: 0, y: 0 },
            ),
        }
    }
}

fn solve_linear(equations: &[Equation], codes: &mut HashMap<String, Point>) {
    const EPS: f64 = 1e-9;

    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut names: Vec<&str> = Vec::new();
    for eq in equations {
        for (name, _) in eq.linear().0 {
            if !codes.contains_key(name) && !index.contains_key(name) {
                index.insert(name, names.len());
                names.push(name);
            }
        }
    }
    let n = names.len();

    let mut rows: Vec<Vec<f64>> = Vec::new();
    for eq in equations {
        let (terms, rhs) = eq.linear();
        let mut row = vec![0.0; n + 2];
        row[n] = rhs.x as f64;
        row[n + 1] = rhs.y as f64;
        for (name, coef) in terms {
            match codes.get(name) {
                Some(p) => {
                    row[n] -= coef * p.x as f64;
                    row[n + 1] -= coef * p.y as f64;
                }
                None => row[index[name]] += coef,
            }
        }
        rows.push(row);
    }

    let m = rows.len();
    let mut pivots: Vec<(usize, usize)> = Vec::new();
    let mut r = 0;
    for c in 0..n {
        if r == m {
            break;
        }
        let p = (r..m)
            .max_by(|&i, &j| rows[i][c].abs().total_cmp(&rows[j][c].abs()))
            .unwrap();
        if rows[p][c].abs() < EPS {
            continue;
        }
        rows.swap(r, p);

        let pivot = rows[r][c];
        for v in rows[r].iter_mut() {
            *v /= pivot;
        }

        let pivot_row = rows[r].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            let f = row[c];
            if i != r && f.abs() > EPS {
                for (v, pv) in row.iter_mut().zip(&pivot_row) {
                    *v -= f * pv;
                }
            }
        }

        pivots.push((r, c));
        r += 1;
    }

    for (r, c) in pivots {
        let row = &rows[r];
        if (0..n).all(|j| j == c || row[j].abs() < EPS) {
            let p = Point {
                x: row[n].round() as i32,
                y: row[n + 1].round() as i32,
            };
            codes.insert(names[c].to_string(), p);
        }
    }
}

fn parse(input: &str) -> HashMap<String, Point> {
    let mut codes: HashMap<String, Point> = HashMap::new();
    let mut to_calculate: Vec<Equation> = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        let id = parts[0].to_string();

        match parts[2] {
            "between" => {
                to_calculate.push(Equation::Between {
                    mid: id,
                    a: parts[3].to_string(),
                    b: parts[5].to_string(),
                });
            }
            "at" => {
                let (x, y) = parts[3].split_once(',').unwrap();
                let p = Point {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                };
                codes.insert(id, p);
            }
            offset => {
                let (x, y) = offset.split_once(',').unwrap();
                to_calculate.push(Equation::Offset {
                    target: id,
                    from: parts[4].to_string(),
                    d: Point {
                        x: x.parse().unwrap(),
                        y: y.parse().unwrap(),
                    },
                });
            }
        }
    }

    solve_linear(&to_calculate, &mut codes);

    codes
}

fn main() {
    let input = std::fs::read_to_string("input/7.txt").expect("could not read file");
    let _test = "A is at 10606,13707\nB is +17,-161 from A\nC is between A and B";

    let codes = parse(&input);

    if let Some(p) = codes.get("X") {
        println!("{}, {}", p.x, p.y);
    }
}
