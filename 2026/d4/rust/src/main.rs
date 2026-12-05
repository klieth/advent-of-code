use std::env;
use std::fs;

type Parsed = Vec<String>;

fn parse(raw: &str) -> Parsed {
    raw.lines().map(|s| String::from(s.trim())).collect()
}

fn resolve_label_segment(substr: &mut String, cmp: &str) -> bool {
    for i in 0..cmp.len() {
        if &cmp[i..i+1] == "?" {
            continue;
        } else if &substr[i..i+1] == "?" {
            substr.replace_range(i..i+1, &cmp[i..i+1])
        } else if substr[i..i+1] != cmp[i..i+1] {
            return false;
        }
    }

    return true;
}

fn min_label(label: &str) -> usize {
    'step: for step in 1..label.len() {
        let mut substr: String = label[0..step].into();

        for anchor in (step..label.len()).step_by(step) {
            let top = label.len().min(anchor + step);
            if !resolve_label_segment(&mut substr, &label[anchor..top]) {
                continue 'step;
            }
        }

        return step;
    }

    label.len()
}

fn part1(data: &Parsed) -> usize {
    data.iter().fold(0, |acc, line| acc + min_label(line))
}

fn part2(data: &Parsed) -> usize {
    min_label(&data.join(""))
}

fn main() {
    let filename = env::args().nth(1).expect("no filename provided");
    let raw = fs::read_to_string(filename).expect("failed to read file");

    let data = parse(&raw);

    let now = std::time::Instant::now();
    let ans = part1(&data);
    println!("part 1 {}ms: {:?}", now.elapsed().as_millis(), ans);
    let now = std::time::Instant::now();
    let ans = part2(&data);
    println!("part 2 {}ms: {:?}", now.elapsed().as_millis(), ans);
}
