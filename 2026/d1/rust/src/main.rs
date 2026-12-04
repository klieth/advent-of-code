use std::env;
use std::fs;
use std::collections::HashMap;

fn parse(raw: &str) -> Vec<usize> {
    raw.lines()
      .map(|l| l.parse().expect("failed to parse usize"))
      .collect()
}

fn part1(data: &[usize]) -> usize {
    let one = data[data.len() - 1];
    let two = data[data.len() - 2];
    let three = data[data.len() - 3];

    one * two * three
}

fn part2(data: &[usize]) -> usize {
    let one = data[0];
    let two = data[1];
    let three = data[2];

    one * two * three
}

fn main() {
    let filename = env::args().nth(1).expect("no filename provided");
    let raw = fs::read_to_string(filename).expect("failed to read file");

    let data = parse(&raw);

    let counts = data.iter().fold(HashMap::new(), |mut cache, item| {
        cache.entry(*item)
            .and_modify(|count| *count += 1)
            .or_insert(1);

        cache
    });

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|(_, v)| *v);
    let sorted: Vec<_> = sorted.into_iter().map(|(k, _)| k).collect();

    println!("part 1: {:?}", part1(&sorted));
    println!("part 2: {:?}", part2(&sorted));
}
