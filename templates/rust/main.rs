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

    let data = parse(&raw);

    println!("part 1: {:?}", part1(&data));
    println!("part 2: {:?}", part2(&data));
}
