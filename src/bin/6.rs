use std::collections::{HashMap, VecDeque}
use std::collections::{HashMap, VecDeque};
use std::fs;

fn parse(input: &str) -> HashMap<i32, Vec<i32>> {
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let (id, rest) = line.split_once('-').expect("line has no '-'");
        let id: i32 = id.parse().expect("id is not a number");

        for item in rest.split(',') {
            let item: i32 = item.trim().parse().expect("neighbour is not a number");
            graph.entry(id).or_default().push(item);
            graph.entry(item).or_default().push(id);
        }
    }

    graph
}

fn peel(mut graph: HashMap<i32, Vec<i32>>) -> i32 {
    loop {
        if graph.len() <= 1 {
            return graph.keys().next().copied().expect("graph without center");
        }

        let to_remove: Vec<i32> = graph
            .iter()
            .filter(|(_, neighbours)| neighbours.len() != 4)
            .map(|(&key, _)| key)
            .collect();

        for key in to_remove {
            if let Some(neighbours) = graph.remove(&key) {
                for n in neighbours {
                    if let Some(list) = graph.get_mut(&n) {
                        list.retain(|&x| x != key);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Node {
    id: i32,
    x: i32,
    y: i32,
}

fn bfs(graph: &HashMap<i32, Vec<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut dist: HashMap<i32, i32> = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        if let Some(neighbours) = graph.get(&node) {
            for &next in neighbours {
                if !dist.contains_key(&next) {
                    dist.insert(next, d + 1);
                    queue.push_back(next);
                }
            }
        }
    }
    dist
}

fn locate(
    graph: &HashMap<i32, Vec<i32>>,
    node_id: i32,
    p1: Node,
    p2: Node,
    p3: Node,
) -> Vec<(i32, i32)> {
    let dist = bfs(graph, node_id);
    let r1 = dist[&p1.id];
    let r2 = dist[&p2.id];
    let r3 = dist[&p3.id];

    let (u1, v1) = (p1.x + p1.y, p1.x - p1.y);
    let (u2, v2) = (p2.x + p2.y, p2.x - p2.y);
    let (u3, v3) = (p3.x + p3.y, p3.x - p3.y);

    let umin = (u1 - r1).max(u2 - r2).max(u3 - r3);
    let umax = (u1 + r1).min(u2 + r2).min(u3 + r3);
    let vmin = (v1 - r1).max(v2 - r2).max(v3 - r3);
    let vmax = (v1 + r1).min(v2 + r2).min(v3 + r3);

    let on_square =
        |u: i32, v: i32, ui: i32, vi: i32, r: i32| (u - ui).abs().max((v - vi).abs()) == r;

    let mut found = Vec::new();
    for (u, v) in [(umin, vmin), (umin, vmax), (umax, vmin), (umax, vmax)] {
        if on_square(u, v, u1, v1, r1) && on_square(u, v, u2, v2, r2) && on_square(u, v, u3, v3, r3)
        {
            let point = ((u + v) / 2, (u - v) / 2);
            if !found.contains(&point) {
                found.push(point);
            }
        }
    }
    found
}

fn main() {
    let input = fs::read_to_string("input/6.txt").expect("could not read input/6.txt");
    let graph = parse(&input);

    println!("{}", peel(graph.clone())); 

    let p1 = Node {
        id: 1,
        x: 47,
        y: 30,
    };
    let p2 = Node {
        id: 2,
        x: 29,
        y: 59,
    };
    let p3 = Node {
        id: 3,
        x: 56,
        y: 35,
    };
    let target = 2026;

    let candidates = locate(&graph, target, p1, p2, p3);
    println!("{:?}", candidates);
}

