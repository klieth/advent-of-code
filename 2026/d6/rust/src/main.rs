use std::env;
use std::fs;
use std::collections::{HashMap, HashSet};

type Parsed = Vec<Vec<usize>>;

fn parse(raw: &str) -> Parsed {
    let data: HashMap<usize, HashSet<usize>> = raw.lines().map(|line| {
        let (base, connections) = line.split_once('-').expect("line didn't have a dash");
        let base = base.parse().expect("part before dash wasn't an integer");
        let connections = connections.split(',').map(|c| c.parse().unwrap()).collect();
        (base, connections)
    }).collect();

    let mut resolved_data = HashMap::new();

    for (base, connections) in data {
        for connection in connections {
            {
                let base_set = resolved_data.entry(base).or_insert_with(|| HashSet::new());
                base_set.insert(connection);
            }
            {
                let connection_set = resolved_data.entry(connection).or_insert_with(|| HashSet::new());
                connection_set.insert(base);
            }
        }
    }

    let mut map = {
        let found_corner = resolved_data.iter()
            .find(|(_, v)| v.len() == 2)
            .map(|(k, _)| *k)
            .expect("failed to find a corner");

        // unwrap: safe because we just found this key in the map
        let mut edges = resolved_data.get(&found_corner).unwrap().iter();

        // 2 x unwrap: safe because we confirmed we're working with a value that has len() == 2
        vec![vec![found_corner, *edges.next().unwrap()], vec![*edges.next().unwrap()]]
    };

    for x in 0.. {
        let is_first_row = x == 0;
        // unwrap: safe because nodes can only be added to the map if they're confirmed in the full hash
        let is_last_row = resolved_data.get(&map[x + 1][0]).unwrap().len() == 2;
        for y in 0.. {
            let current_node = map[x][y];

            // collect edges from node below
            let edges_below = resolved_data.get(&map[x + 1][y]).unwrap();
            // collect edges from node right
            let edges_right = resolved_data.get(&map[x][y + 1]).unwrap();
            // find the intersection, skipping the current node; the one remaining is the node diagonally below-right
            let intersection = *edges_below.intersection(edges_right).filter(|n| **n != current_node).next().expect("no intersection between the given nodes found");
            map[x + 1].push(intersection);
            
            // if we're at the end of the row, the next will only have 3 edges (or 2 in the top row), and we can stop here.
            if (is_first_row && edges_right.len() == 2) || (!is_first_row && edges_right.len() == 3) {
                break;
            }

            // if this is the first row, the remaining edge from node right is node right right
            if is_first_row {
                let right_right = edges_right.iter().filter(|n| **n != current_node && **n != intersection).next().unwrap();
                map[x].push(*right_right);
            }
        }

        if is_last_row {
            break;
        } else {
            // unwrap: safe because there's always at least one entry in the current row.
            let row_start = resolved_data.get(&map[x + 1][0]).unwrap().iter().filter(|n| {
                **n != map[x + 1][1] && **n != map[x][0]
            })
                .next()
                // unwrap: safe because there's always at least one edge not covered by the filter condition guaranteed by the input
                .unwrap();
            map.push(vec![*row_start]);
        }
    }

    map
}

fn part1(data: &Parsed) -> usize {
    let center = data.len() / 2;
    data[center][center]
}

fn part2(data: &Parsed) -> String {
    let center = (data.len() / 2) as isize;

    let mut one = (0, 0);
    let mut two = (0, 0);
    let mut three = (0, 0);
    let mut goal = (0, 0);

    for (x, row) in data.iter().enumerate() {
        for (y, &n) in row.iter().enumerate() {
            if n == 1 {
                print!("{}", n);
                one = (x, y);
            } else if n == 2 {
                print!("{}", n);
                two = (x, y);
            } else if n == 3 {
                print!("{}", n);
                three = (x, y);
            } else if n == 2026 {
                print!("X");
                goal = (x, y);
            } else {
                print!(".");
            }
        }
        println!();
    }
    println!("points: {:?} {:?} {:?} {:?}", &one, &two, &three, &goal);

    // change the axis to the middle to make rotating and scaling easy
    let mut one_p = (one.0 as isize - center, one.1 as isize - center);
    let mut two_p = (two.0 as isize - center, two.1 as isize - center);
    let mut three_p = (three.0 as isize - center, three.1 as isize - center);
    let mut goal_p = (goal.0 as isize - center, goal.1 as isize - center);
    println!("into operating space: {:?} {:?} {:?}", &one_p, &two_p, &three_p);

    // rotate until "two" is in the top right corner
    let mut rotations = 0;
    while two_p.0 > 0 || two_p.1 < 0 {
        one_p = (one_p.1, -one_p.0);
        two_p = (two_p.1, -two_p.0);
        three_p = (three_p.1, -three_p.0);
        goal_p = (goal_p.1, -goal_p.0);
        println!("attempting rotation: {:?} {:?} {:?}", &one_p, &two_p, &three_p);

        rotations += 1;
        if rotations == 4 {
            panic!("attempted to rotate too many times and didn't find the correct orientation");
        }
    }
    println!("rotated: {:?} {:?} {:?}", &one_p, &two_p, &three_p);

    // flip over "y = -x" if "one" is not the leftmost (in this case, this means "y" is most negative)
    if one_p.1.min(two_p.1).min(three_p.1) != one_p.1 {
        print!("flipping... ");
        one_p = (-one_p.1, -one_p.0);
        two_p = (-two_p.1, -two_p.0);
        three_p = (-three_p.1, -three_p.0);
        goal_p = (-goal_p.1, -goal_p.0);
    }
    println!("flipped: {:?} {:?} {:?}", &one_p, &two_p, &three_p);

    // return to the original coordinate scheme
    one = ((one_p.0 + center) as usize, (one_p.1 + center) as usize);
    two = ((two_p.0 + center) as usize, (two_p.1 + center) as usize);
    three = ((three_p.0 + center) as usize, (three_p.1 + center) as usize);
    goal = ((goal_p.0 + center) as usize, (goal_p.1 + center) as usize);
    println!("back to problem sapce: {:?} {:?} {:?}", &one, &two, &three);

    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35
    // find how much to translate the points
    let translation = (47 - one.0 as isize, 30 - one.1 as isize);

    format!("{},{}", goal.0 as isize + translation.0, goal.1 as isize + translation.1)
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
