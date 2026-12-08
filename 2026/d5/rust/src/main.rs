use std::env;
use std::fs;
use std::collections::HashSet;

use regex::regex;

enum Button {
    Num(u8),
    Mul(u8),
    Div(u8),
    Replace(char, char),
    Oct,
    Bksp,
}

impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        use Button::*;

        write!(f, "[")?;
        match self {
            Num(x) => write!(f, "{}", x)?,
            Mul(x) => write!(f, "*{}", x)?,
            Div(x) => write!(f, "/{}", x)?,
            Replace(x, y) => write!(f, "{}->{}", x, y)?,
            Oct => write!(f, "oct")?,
            Bksp => write!(f, "bksp")?,
        }
        write!(f, "]")
    }
}

trait ButtonPressable {
    fn press(&self, button: &Button) -> usize;
}

impl ButtonPressable for usize {
    fn press(&self, button: &Button) -> usize {
        use Button::*;

        // ascii trick is safe because all numbers are guarateed single digit via regex
        let new = match button {
            Num(x) => {
                (self * 10) + *x as usize
            }
            Mul(x) => {
                self * *x as usize
            }
            Div(x) => {
                self / *x as usize
            }
            Replace(x, y) => {
                let s: String = self.to_string().chars().map(|c| {
                    if c == *x { *y } else { c }
                }).collect();
                // unwrap: safe because the parser ensures the replacement is another number
                s.parse().unwrap()
            }
            Oct => {
                let s = format!("{:o}", self);
                // unwrap: safe because octal always outputs base 10 safe digits
                s.parse().unwrap()
            }
            Bksp => {
                self / 10
            }
        };

        if new > 9999 { *self } else { new }
    }
}

type Parsed = Vec<Button>;

fn parse(raw: &str) -> Parsed {
    use Button::*;
    
    raw.split(" ").map(|raw_button| {
        let num = regex!(r"\[(\d)\]");
        let mul = regex!(r"\[\*(\d)\]");
        let div = regex!(r"\[/(\d)\]");
        let replace = regex!(r"\[(\d)->(\d)\]");
        let oct = regex!(r"\[oct\]");
        let bksp = regex!(r"\[bksp\]");

        if let Some(c) = num.captures(raw_button) {
            return Num(c.get(1).unwrap().as_str().parse().expect("failed to parse integer from button"));
        }

        if let Some(c) = mul.captures(raw_button) {
            return Mul(c.get(1).unwrap().as_str().parse().expect("failed to parse integer from button"));
        }

        if let Some(c) = div.captures(raw_button) {
            return Div(c.get(1).unwrap().as_str().parse().expect("failed to parse integer from button"));
        }

        if let Some(c) = replace.captures(raw_button) {
            return Replace(
                c.get(1).unwrap().as_str().parse().expect("failed to parse integer from button"),
                c.get(2).unwrap().as_str().parse().expect("failed to parse integer from button"),
            );
        }

        if let Some(_) = oct.captures(raw_button) {
            return Oct;
        }

        if let Some(_) = bksp.captures(raw_button) {
            return Bksp;
        }

        panic!("failed to parse: {}", raw_button);
    }).collect()
}

fn part1(data: &Parsed) -> usize {
    let mut found = HashSet::new();
    found.insert(0);

    for x in 0..data.len() {
        let sx = 0.press(&data[x]);
        if found.insert(sx) {
            //println!("{}: {}", &data[x], sx);
        }
        
        for y in 0..data.len() {
            let sy = sx.press(&data[y]);
            if found.insert(sy) {
                //println!("{} {}: {}", &data[x], &data[y], sy);
            }

            for z in 0..data.len() {
                let sz = sy.press(&data[z]);
                if found.insert(sz) {
                    //println!("{} {} {}: {}", &data[x], &data[y], &data[z], sz);
                }
            }
        }
    }

    found.into_iter().sum()
}

fn press_all_the_buttons(current_display: usize, data: &Parsed, found: &mut HashSet<usize>) {
    for x in 0..data.len() {
        let sx = current_display.press(&data[x]);

        if found.insert(sx) {
            press_all_the_buttons(sx, data, found);
        }
    }
}

fn part2(data: &Parsed) -> usize {
    let mut found = HashSet::new();
    found.insert(0);

    press_all_the_buttons(0, data, &mut found);

    found.into_iter().sum()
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
