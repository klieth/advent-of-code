use std::env;
use std::fs;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Top,
    Bottom,
    Left,
    Right,
}
use Direction::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Node {
    Trace(Direction, Direction),
    Obstructed,
    Broken,
}
use Node::*;

impl Node {
    fn has(&self, q: Direction) -> bool {
        match self {
            Trace(a, b) => *a == q || *b == q,
            _ => false,
        }
    }

    fn print_cost(&self) -> usize {
        match self {
            Trace(Top, Bottom) => 2,
            Trace(Bottom, Top) => 2,
            Trace(Left, Right) => 3,
            Trace(Right, Left) => 3,
            Trace(Bottom, Right) => 5,
            Trace(Right, Bottom) => 5,
            Trace(Left, Bottom) => 7,
            Trace(Bottom, Left) => 7,
            Trace(Top, Right) => 11,
            Trace(Right, Top) => 11,
            Trace(Top, Left) => 13,
            Trace(Left, Top) => 13,
            Trace(a, b) => panic!("illegal trace: {:?} {:?}", a, b),
            Obstructed => panic!("can't print obstructed"),
            Broken => panic!("can't print broken"),
        }
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let c = match self {
            Obstructed => '#',
            Broken => '.',
            Trace(Top, Bottom) => '|',
            Trace(Bottom, Top) => '|',
            Trace(Left, Right) => '-',
            Trace(Right, Left) => '-',
            Trace(Bottom, Right) => 'F',
            Trace(Right, Bottom) => 'F',
            Trace(Left, Bottom) => '7',
            Trace(Bottom, Left) => '7',
            Trace(Top, Right) => 'L',
            Trace(Right, Top) => 'L',
            Trace(Top, Left) => 'J',
            Trace(Left, Top) => 'J',
            Trace(a, b) => panic!("illegal trace: {:?} {:?}", a, b),
        };

        write!(f, "{}", c)
    }
}

type Parsed = Vec<Vec<Node>>;

fn print_circuit_board(b: &Parsed) {
    for row in b {
        for trace in row {
            print!("{}", trace);
        }
        println!();
    }
}

fn parse(raw: &str) -> Parsed {
    raw.lines().map(|line| {
        line.chars().map(|c| {
            match c {
                '#' => Obstructed,
                '.' => Broken,
                '|' => Trace(Top, Bottom),
                '-' => Trace(Left, Right),
                'F' => Trace(Bottom, Right),
                '7' => Trace(Left, Bottom),
                'L' => Trace(Top, Right),
                'J' => Trace(Top, Left),
                _ => panic!("unrecognized character: {:?}", c),
            }
        }).collect()
    }).collect()
}

struct TraceBuilder {
    certain: Vec<Direction>,
    maybe: Vec<Direction>,
}

impl TraceBuilder {
    fn new() -> TraceBuilder {
        TraceBuilder {
            certain: Vec::new(),
            maybe: Vec::new(),
        }
    }

    fn build(self) -> Option<Node> {
        if self.certain.len() == 2 {
            Some(Trace(self.certain[0], self.certain[1]))
        } else if self.certain.len() == 1 && self.maybe.len() == 1 {
            Some(Trace(self.certain[0], self.maybe[0]))
        } else if self.certain.len() == 0 && self.maybe.len() == 2 {
            Some(Trace(self.maybe[0], self.maybe[1]))
        } else {
            None
        }
    }
}

fn deduce_trace(data: &Parsed, x: usize, y: usize) -> Option<Node> {
    let mut builder = TraceBuilder::new();

    if x != 0 {
        if data[x - 1][y] == Broken {
            builder.maybe.push(Top);
        } else if data[x - 1][y].has(Bottom) {
            builder.certain.push(Top);
        }
    }

    if x != data.len() - 1 {
        if data[x + 1][y] == Broken {
            builder.maybe.push(Bottom);
        } else if data[x + 1][y].has(Top) {
            builder.certain.push(Bottom);
        }
    }
    
    if y != 0 {
        if data[x][y - 1] == Broken {
            builder.maybe.push(Left);
        } else if data[x][y - 1].has(Right) {
            builder.certain.push(Left);
        }
    }
    
    if y != data[0].len() - 1 {
        if data[x][y + 1] == Broken {
            builder.maybe.push(Right);
        } else if data[x][y + 1].has(Left) {
            builder.certain.push(Right);
        }
    }
    
    builder.build()
}

fn part1(data: &Parsed) -> usize {
    let mut reconstructed: Vec<_> = data.iter().cloned().collect();

    let mut all_traces_fixed = false;

    while !all_traces_fixed {
        all_traces_fixed = true;

        for x in 0..reconstructed.len() {
            for y in 0..reconstructed[x].len() {
                if reconstructed[x][y] == Broken {
                    if let Some(t) = deduce_trace(&reconstructed, x, y) {
                        all_traces_fixed = false;
                        reconstructed[x][y] = t;
                    }
                }
            }
        }
    }

    let mut total_cost = 0;

    for (x, row) in reconstructed.iter().enumerate() {
        for (y, trace) in row.iter().enumerate() {
            if *trace == Broken || *trace == Obstructed { continue; }
            total_cost += (1 + x + (y * 1000)) * trace.print_cost();
        }
    }

    total_cost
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
