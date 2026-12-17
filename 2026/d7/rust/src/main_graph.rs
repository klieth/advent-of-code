use std::env;
use std::fs;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use regex::regex;

type Parsed = HashMap<String, Node>;

#[derive(Debug)]
struct Node {
    name: String,
    location: Cell<Option<(isize, isize)>>,
    edges: Vec<Edge>,
}

impl Node {
    fn new(name: String) -> Self {
        Node {
            name,
            location: Cell::new(None),
            edges: Vec::new(),
        }
    }

    fn resolve_location(&self, graph: &Parsed) -> Option<(isize, isize)> {
        let mut visited = HashSet::new();
        self.resolve_location_inner(graph, &mut visited)
    }

    fn resolve_location_inner(&self, graph: &Parsed, visited: &mut HashSet<String>) -> Option<(isize, isize)> {
        println!("{}searching: {}", "| ".repeat(visited.len()), self.name);
        if let Some((x, y)) = self.location.get() {
            println!("{} location known", "| ".repeat(visited.len()));
            return Some((x, y));
        }

        visited.insert(self.name.clone());

        for edge in self.edges.iter() {
            println!("{} {} edge {:?}", "| ".repeat(visited.len() - 1), self.name, edge);
            if let Some((x, y)) = edge.resolve(graph, visited) {
                println!("setting node {} to ({}, {})", self.name, x, y);
                self.location.set(Some((x, y)));
                visited.remove(&self.name);
                return Some((x, y));
            }
        }

        println!("{}giving up: {}", "| ".repeat(visited.len()), self.name);
        visited.remove(&self.name);
        None
    }
}

#[derive(Debug)]
enum Edge {
    Relative(String, isize, isize),
    MiddleOfBetween(String, String),
    EndOfBetween { midpoint: String, other_end: String },
}
use Edge::*;

impl Edge {
    fn resolve(&self, graph: &Parsed, visited: &mut HashSet<String>) -> Option<(isize, isize)> {
        match self {
            Relative(target, dx, dy) => {
                let target = graph.get(target).expect("edge referenced node that wasn't present");
                if visited.contains(&target.name) { return None; }

                let (x, y) = target.resolve_location_inner(graph, visited)?;

                Some((x + dx, y + dy))
            }
            MiddleOfBetween(target1, target2) => {
                let target1 = graph.get(target1).expect("edge referenced node that wasn't present");
                if visited.contains(&target1.name) { return None; }

                let target2 = graph.get(target2).expect("edge referenced node that wasn't present");
                if visited.contains(&target2.name) { return None; }

                let (x1, y1) = target1.resolve_location_inner(graph, visited)?;
                let (x2, y2) = target2.resolve_location_inner(graph, visited)?;

                Some(((x1 + x2) / 2, (y1 + y2) / 2))
            }
            EndOfBetween { midpoint, other_end } => {
                let midpoint = graph.get(midpoint).expect("edge referenced node that wasn't present");
                if visited.contains(&midpoint.name) { return None; }

                let other_end = graph.get(other_end).expect("edge referenced node that wasn't present");
                if visited.contains(&other_end.name) { return None; }

                let (mx, my) = midpoint.resolve_location_inner(graph, visited)?;
                let (ex, ey) = other_end.resolve_location_inner(graph, visited)?;

                Some(((mx * 2) - ex, (my * 2) - ey))
            }
        }
    }
}

fn parse(raw: &str) -> Parsed {
    let at = regex!(r"(\w+) is at (\d+),(\d+)");
    let relative = regex!(r"(\w+) is ([+-])(\d+),([+-])(\d+) from (\w+)");
    let between = regex!(r"(\w+) is between (\w+) and (\w+)");

    let mut map = HashMap::new();

    for line in raw.lines() {
        if let Some(c) = at.captures(line) {
            let name = c.get(1).unwrap().as_str().to_string();
            let x = c.get(2).unwrap().as_str().parse().expect("failed to parse integer");
            let y = c.get(3).unwrap().as_str().parse().expect("failed to parse integer");

            let node = map.entry(name.clone()).or_insert_with(|| Node::new(name));
            node.location.set(Some((x, y)));

            continue;
        }

        if let Some(c) = relative.captures(line) {
            let name = c.get(1).unwrap().as_str().to_string();
            let xs = c.get(2).unwrap().as_str().to_string();
            let x: isize = c.get(3).unwrap().as_str().parse().expect("failed to parse integer");
            let ys = c.get(4).unwrap().as_str().to_string();
            let y: isize = c.get(5).unwrap().as_str().parse().expect("failed to parse integer");
            let target = c.get(6).unwrap().as_str().to_string();

            // write the edge in the explicit direction
            let node = map.entry(name.clone()).or_insert_with(|| Node::new(name.clone()));
            node.edges.push(Relative (
                target.clone(),
                if xs == "-" { -x } else { x },
                if ys == "-" { -y } else { y },
            ));

            let node = map.entry(target.clone()).or_insert_with(|| Node::new(target));
            node.edges.push(Relative (
                name,
                if xs == "-" { x } else { -x },
                if ys == "-" { y } else { -y },
            ));

            continue;
        }

        if let Some(c) = between.captures(line) {
            let name = c.get(1).unwrap().as_str().to_string();
            let fst = c.get(2).unwrap().as_str().to_string();
            let snd = c.get(3).unwrap().as_str().to_string();

            let node = map.entry(name.clone()).or_insert_with(|| Node::new(name.clone()));
            node.edges.push(MiddleOfBetween(fst.clone(), snd.clone()));

            let node = map.entry(fst.clone()).or_insert_with(|| Node::new(fst.clone()));
            node.edges.push(EndOfBetween { midpoint: name.clone(), other_end: snd.clone() });

            let node = map.entry(snd.clone()).or_insert_with(|| Node::new(snd));
            node.edges.push(EndOfBetween { midpoint: name, other_end: fst });

            continue;
        }

        panic!("line didn't match any matcher!: {:?}", line);
    }

    map
}

fn part1(data: &Parsed) -> String {
    let shovel = data.get("SHOVEL").expect("couldn't find SHOVEL in data set");
    let Some((x, y)) = shovel.resolve_location(&data) else {
        panic!("failed to find SHOVEL location");
    };

    format!("{},{}", x, y)
}

fn part2(data: &Parsed) -> String {
    let quantum_uncertainty = data.get("X").expect("couldn't find X in data set");
    let Some((x, y)) = quantum_uncertainty.resolve_location(&data) else {
        panic!("failed to find X location");
    };

    format!("{},{}", x, y)
}

fn main() {
    let filename = env::args().nth(1).expect("no filename provided");
    let raw = fs::read_to_string(filename).expect("failed to read file");

    let now = std::time::Instant::now();
    let data = parse(&raw);
    println!("parsing data {}ms", now.elapsed().as_millis());

    /*
    let now = std::time::Instant::now();
    let ans = part1(&data);
    println!("part 1 {}ms: {:?}", now.elapsed().as_millis(), ans);
    */
    let now = std::time::Instant::now();
    let ans = part2(&data);
    println!("part 2 {}ms: {:?}", now.elapsed().as_millis(), ans);
}
