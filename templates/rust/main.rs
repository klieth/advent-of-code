use std::env;
use std::fs;

type Parsed = ();

fn parse(raw: &str) -> Parsed {
    todo!()
}

fn part1(data: &Parsed) -> usize {
    todo!()
}

fn part2(data: &Parsed) -> usize {
    todo!()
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
