use std::env;
use std::fs;

struct Parsed {
    seed: Vec<char>,
    start: usize,
    length: usize,
}

fn parse(raw: &str) -> Parsed {
    let mut lines = raw.lines();

    let seed = lines.next().expect("no seed line").trim_start_matches("Seed: ").to_string().chars().collect();
    let start = lines.next().expect("no start line").trim_start_matches("Password start: ").parse().expect("start wasn't an integer");
    let length = lines.next().expect("no length line").trim_start_matches("Password length: ").parse().expect("length wasn't an integer");

    Parsed { seed, start, length }
}

fn triangle_root(n: usize) -> usize {
    let n = n as f64;

    let root = (1.0 + (8.0 * n)).sqrt();

    ((root - 1.0) / 2.0).floor() as usize
}

fn triangle_number(n: usize) -> usize {
    (n * (n + 1)) / 2
}

fn read_password_char(seed: &[char], idx: usize) -> char {
    seed[read_password_index(seed.len(), idx)]
}

fn read_password_index(seed_length: usize, idx: usize) -> usize {
    if idx < seed_length {
        idx
    } else {
        let idx = idx - seed_length;
        let tr = triangle_root(idx);
        let tn = triangle_number(tr);
        let lookup = (2 * tr) + tn - idx;

        read_password_index(seed_length, lookup)
    }
}

fn read_password(seed: &[char], start: usize, length: usize) -> String {
    (start..(start + length)) .map(|idx| read_password_char(seed, idx)).collect()
}

fn part1(data: &Parsed) -> String {
    read_password(&data.seed, data.start - 1, data.length)
}

fn part2(data: &Parsed) -> String {
    read_password(&data.seed, data.start - 1 + 100000000000000, data.length)
}

fn main() {
    let filename = env::args().nth(1).expect("no filename provided");
    let raw = fs::read_to_string(filename).expect("failed to read file");

    let now = std::time::Instant::now();
    let data = parse(&raw);
    println!("parsing data {}ms", now.elapsed().as_millis());

    let now = std::time::Instant::now();
    let ans = part1(&data);
    println!("part 1 {}ms: {:?}", now.elapsed().as_millis(), ans);
    let now = std::time::Instant::now();
    let ans = part2(&data);
    println!("part 2 {}ms: {:?}", now.elapsed().as_millis(), ans);
}


/*
 0 1 : y = -x + 0
 1 2 : y = -x + 3
 3 3 : y = -x + 7
 6 4 : y = -x + 12
10 5 : y = -x + 18
15 6 : y = -x + 25
*/


