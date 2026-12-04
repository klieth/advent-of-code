use std::env;
use std::fs;

type Parsed = Vec<Vec<bool>>;

fn parse(raw: &str) -> Parsed {
    raw.lines().map(|line| line.chars().filter_map(|c| match c {
        '#' => Some(true),
        '.' => Some(false),
        _ => None,
    }).collect()).collect()
}

fn find_aligned_squares(data: &Parsed, x: usize, y: usize) -> usize {
    ((x + 1)..data.len()).fold(0, |squares, xx| {
        if data[xx][y] && (y + (xx - x)) < data[x].len() && data[x][y + (xx - x)] && data[xx][y + (xx - x)] {
            squares + 1
        } else {
            squares
        }
    })
}

fn part1(data: &Parsed) -> usize {
    (0..data.len()).fold(0, |squares, x| {
        squares + (0..data[x].len()).fold(0, |row_squares, y| {
            if data[x][y] {
                row_squares + find_aligned_squares(data, x, y)
            } else {
                row_squares
            }
        })
    })
}

fn find_unaligned_squares(data: &Parsed, x: usize, y: usize) -> usize {
    let mut squares = 0;
    println!("finding {x} {y}");

    // square is anchored in its bottom right corner
    for new_x in 0..=x {
        for new_y in 0..y {
            let mut xx = new_x;
            let mut yy = new_y;

            // check the first corner ccw
            if !data[xx][yy] { continue; }

            // capture the step size between corners
            let dx = x - xx;
            let dy = y - yy;
            print!("  checking {xx}({dx}) {yy}({dy})...");

            // check the second corner ccw
            if dy > xx { println!("c2 fail dy"); continue; }
            xx -= dy;
            yy += dx;

            let Some(true) = data[xx].get(yy) else { println!("c2 fail {xx} {yy}"); continue; };

            // check the third corner ccw
            xx += dx;
            yy += dy;

            let Some(true) = data.get(xx).and_then(|d| d.get(yy)) else { println!("c3 fail {xx} {yy}"); continue; };

            squares += 1;

            println!("found");
        }
    }

    squares
}

fn part2(data: &Parsed) -> usize {
    (0..data.len()).fold(0, |squares, x| {
        squares + (0..data[x].len()).fold(0, |row_squares, y| {
            if data[x][y] {
                row_squares + find_unaligned_squares(data, x, y)
            } else {
                row_squares
            }
        })
    })
}

fn main() {
    let filename = env::args().nth(1).expect("no filename provided");
    let raw = fs::read_to_string(filename).expect("failed to read file");

    let data = parse(&raw);

    println!("part 1: {:?}", part1(&data));
    println!("part 2: {:?}", part2(&data));
}
