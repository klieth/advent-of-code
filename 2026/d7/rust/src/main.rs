use std::env;
use std::fs;
use std::collections::HashMap;
use regex::regex;
use num::{
    rational::Ratio,

    Zero,
    One,
};

type Frac = Ratio<isize>;

#[derive(Debug)]
struct Matrix {
    index_cache: HashMap<String, usize>,
    data: Vec<(Vec<Frac>, (Frac, Frac))>,
}

impl std::fmt::Display for Matrix {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        if self.index_cache.len() == 0 { return write!(f, "<empty matrix>"); }

        let mut indices: Vec<_> = self.index_cache.iter().map(|(name, idx)| (name, *idx)).collect();
        indices.sort_by_key(|(_, idx)| *idx);

        for (name, _) in indices {
            write!(f, "{:>3}", name)?;
        }
        write!(f, " |   x   y")?;

        for (coefficients, (x, y)) in self.data.iter() {
            write!(f, "\n")?;

            for c in coefficients {
                write!(f, "{:>3}", c)?;
            }

            write!(f, " | {:>3} {:>3}", x, y)?;
        }

        Ok( () )
    }
}

impl Matrix {
    fn new() -> Self {
        Matrix {
            index_cache: HashMap::new(),
            data: Vec::new(),
        }
    }

    fn get<N: std::borrow::Borrow<str>>(&self, node: N) -> (isize, isize) {
        let row_idx = *self.index_cache.get(node.borrow()).unwrap();
        let (_, (_, (x, y))) = self.data.iter().enumerate().find(|(idx, row)| {
            !row.0[row_idx].is_zero() && (0..*idx).all(|i| row.0[i].is_zero())
        }).expect("didn't find guarateed node in data set");

        let x = x.reduced();
        let y = y.reduced();

        if !x.is_integer() { panic!("x is not integer: {}", x); }
        if !y.is_integer() { panic!("y is not integer: {}", y); }

        (x.to_integer(), y.to_integer())
    }

    fn gaussian_elimination(&mut self) {
        // number of iterations is the lesser of the number of rows or columns
        let iterations = self.data.len().min(self.index_cache.len());

        let mut base_col = 0;

        // Reduced Row Echelon Form
        for base_row in 0..iterations {
            'find_valid_row: while self.data[base_row].0[base_col].is_zero() {
                for candidate_row in (base_row + 1)..self.data.len() {
                    if !self.data[candidate_row].0[base_col].is_zero() {
                        self.data.swap(candidate_row, base_row);
                        break 'find_valid_row;
                    }
                }

                base_col += 1;
            }

            {
                let (ref mut coefficients, (ref mut x, ref mut y)) = self.data[base_row];

                let divisor = coefficients[base_col];
                // This column must have been completely simplified out
                if divisor.is_zero() { continue; }
            
                for col in 0..coefficients.len() {
                    coefficients[col] /= divisor;
                }

                *x /= divisor;
                *y /= divisor;
            }

            for row in (base_row+1)..self.data.len() {
                // uwrap safe because indices are proven not to overlap and checked to be within valid range
                let [
                    (coefficients, (x, y)),
                    (row_coefficients, (row_x, row_y)),
                ] = self.data.get_disjoint_mut([base_row, row]).unwrap();

                let multiplier = row_coefficients[base_col];
                // row already doesn't have any of this coefficient; just skip it
                if multiplier.is_zero() { continue; }

                for col in base_col..row_coefficients.len() {
                    row_coefficients[col] -= coefficients[col] * multiplier;
                }

                *row_x -= *x * multiplier;
                *row_y -= *y * multiplier;
            }
        }
        println!("rref");
        println!("{}", self);

        // Back Propagation
        for base_row in (1..self.data.len()).rev() {
            let pivot = self.data[base_row].0.iter()
                .enumerate().find(|(idx, n)| !n.is_zero()).expect("empty row in matrix").0;

            for target_row in (0..base_row).rev() {
                let [
                    (base_coefficients, (base_x, base_y)),
                    (target_coefficients, (target_x, target_y)),
                ] = self.data.get_disjoint_mut([base_row, target_row]).unwrap();
                let multiplier = target_coefficients[pivot];

                for col in pivot..base_coefficients.len() {
                    target_coefficients[col] -= base_coefficients[col] * multiplier;
                }

                *target_x -= *base_x * multiplier;
                *target_y -= *base_y * multiplier;
            }
        }

        println!("back propagation");
        println!("{}", self);
    }
}

#[derive(Debug)]
struct MatrixBuilder {
    next_index: usize,
    mat: Matrix,
}

impl MatrixBuilder {
    fn new() -> Self {
        let mut builder = MatrixBuilder {
            next_index: 0,
            mat: Matrix::new(),
        };

        /*
        builder.insert_column("SHOVEL".into());
        builder.insert_column("X".into());
        */

        builder
    }

    fn build(mut self) -> Matrix {
        self.mat.gaussian_elimination();

        self.mat
    }

    fn insert_column(&mut self, name: String) -> usize {
        let new_index = self.next_index;
        self.next_index += 1;

        self.mat.index_cache.insert(name, new_index);

        for row in self.mat.data.iter_mut() {
            row.0.push(Frac::zero());
        }

        new_index
    }

    fn ensure_column(&mut self, name: &String) -> usize {
        match self.mat.index_cache.get(name) {
            Some(v) => *v,
            None => self.insert_column(name.clone()),
        }
    }

    fn new_row(&mut self) -> Vec<Frac> {
        vec![Frac::zero(); self.mat.index_cache.len()]
    }

    fn insert_loc(&mut self, name: String, x: isize, y: isize) {
        let name_idx = self.ensure_column(&name);

        let mut new_row = self.new_row();

        new_row[name_idx] = Frac::one();
        let x = Frac::new(x, 1);
        let y = Frac::new(y, 1);

        self.mat.data.push((new_row, (x, y)));
    }

    fn insert_relative(&mut self, name: String, x: isize, y: isize, target: String) {
        let name_idx = self.ensure_column(&name);
        let target_idx = self.ensure_column(&target);

        let mut new_row = self.new_row();

        new_row[name_idx] = Frac::one();
        new_row[target_idx] = -Frac::one();
        let x = Frac::new(x, 1);
        let y = Frac::new(y, 1);

        self.mat.data.push((new_row, (x, y)));
    }

    fn insert_between(&mut self, name: String, fst: String, snd: String) {
        let name_idx = self.ensure_column(&name);
        let fst_idx = self.ensure_column(&fst);
        let snd_idx = self.ensure_column(&snd);

        let mut new_row = self.new_row();

        new_row[name_idx] = Frac::one() + Frac::one();
        new_row[fst_idx] = -Frac::one();
        new_row[snd_idx] = -Frac::one();

        let x = Frac::zero();
        let y = Frac::zero();

        self.mat.data.push((new_row, (x, y)));
    }
}

type Parsed = Matrix;

fn parse(raw: &str) -> Parsed {
    let at = regex!(r"(\w+) is at (\d+),(\d+)");
    let relative = regex!(r"(\w+) is ([+-])(\d+),([+-])(\d+) from (\w+)");
    let between = regex!(r"(\w+) is between (\w+) and (\w+)");

    let mut builder = MatrixBuilder::new();

    for line in raw.lines() {
        if let Some(c) = at.captures(line) {
            let name = c.get(1).unwrap().as_str().to_string();
            let x = c.get(2).unwrap().as_str().parse().expect("failed to parse integer");
            let y = c.get(3).unwrap().as_str().parse().expect("failed to parse integer");

            builder.insert_loc(name, x, y);

            continue;
        }

        if let Some(c) = relative.captures(line) {
            let name = c.get(1).unwrap().as_str().to_string();
            let xs = c.get(2).unwrap().as_str().to_string();
            let x: isize = c.get(3).unwrap().as_str().parse().expect("failed to parse integer");
            let ys = c.get(4).unwrap().as_str().to_string();
            let y: isize = c.get(5).unwrap().as_str().parse().expect("failed to parse integer");
            let target = c.get(6).unwrap().as_str().to_string();

            let x = if xs == "-" { -x } else { x };
            let y = if ys == "-" { -y } else { y };
            builder.insert_relative(name, x, y, target);

            continue;
        }

        if let Some(c) = between.captures(line) {
            let name = c.get(1).unwrap().as_str().to_string();
            let fst = c.get(2).unwrap().as_str().to_string();
            let snd = c.get(3).unwrap().as_str().to_string();

            builder.insert_between(name, fst, snd);

            continue;
        }

        panic!("line didn't match any matcher!: {:?}", line);
    }

    builder.build()
}

fn part1(data: &Parsed) -> String {
    let (x, y) = data.get("SHOVEL");

    format!("{},{}", x, y)
}

fn part2(data: &Parsed) -> String {
    let (x, y) = data.get("X");

    format!("{},{}", x, y)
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
