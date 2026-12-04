use std::env;
use std::fs;

fn parse(raw: &str) -> Vec<usize> {
    raw.trim().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected color found: {}", &c),
    }).collect()
}

fn part1(data: &[usize]) -> usize {
    data.iter().fold((0, 0), |acc, &item| {
        let (cur_color, cur_loc) = acc;

        let next_loc = if cur_color < item {
            cur_loc + item - cur_color
        } else if cur_color == item {
            cur_loc + 6
        } else {
            cur_loc + 6 - cur_color + item
        };

        (item, next_loc)
    }).1
}

fn part2(data: &[usize]) -> usize {
    let mut amts = data.iter().fold([0; 6], |mut acc, item| {
        acc[*item] += 1;

        acc
    });

    // since we start on 'r', our step to the next 'r' is actually the largest, not the smallest.
    amts.rotate_left(1);
    dbg!(&amts);

    [1, 2, 3, 4, 5, 0].into_iter()
        .zip(amts.into_iter())
        .zip(1..7)
        .rev()
        .fold((0, 0), |(dist, last_step_size), ((color, count), step_size)| {
            if count > 0 {
                let new_dist = dist + (6 - last_step_size + color) + ((count - 1) * 6);
                (new_dist, step_size)
            } else {
                (dist, last_step_size)
            }
        }).0
}

fn main() {
    let filename = env::args().nth(1).expect("no filename provided");
    let raw = fs::read_to_string(filename).expect("failed to read file");

    let data = parse(&raw);

    println!("part 1: {:?}", part1(&data));
    println!("part 2: {:?}", part2(&data));
}
