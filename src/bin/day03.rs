use std::ops::Index;

use aoc2026::get_file;

fn main() {
    let file = get_file();
    let file = file.trim();
    let mut mat = Matrix::new(file);
    let trees = mat.find_trees();
    println!("{}", mat.find_squares(trees.clone()));
    println!("{}", mat.find_rotated_squares(trees.clone()));
}

#[derive(Debug)]
struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<char>,
    current_iter: usize,
}

impl Matrix {
    pub fn new(raw: &str) -> Matrix {
        let mut rows = 0;
        let mut cols = 0;
        let mut data = Vec::new();
        for line in raw.lines() {
            let mut bytes = line.chars().collect::<Vec<char>>();
            if bytes.len() > cols {
                cols = bytes.len();
            }
            rows += 1;
            data.append(&mut bytes);
        }

        Matrix {
            rows,
            cols,
            data,
            current_iter: 0,
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn get(&self, x: usize, y: usize) -> Option<char> {
        if x >= self.cols() || y >= self.rows() {
            None
        } else {
            Some(self[(x, y)])
        }
    }

    pub fn find_trees(&mut self) -> Vec<(usize, usize)> {
        let mut trees = Vec::new();
        for (x, y, v) in self {
            if v == '#' {
                trees.push((x, y));
            }
        }
        trees
    }
    fn find_squares(&self, trees: Vec<(usize, usize)>) -> usize {
        let mut squares = 0;
        for i in 0..trees.len() {
            let tree = trees[i];
            let (x, y) = tree;
            for v in &trees[i + 1..] {
                if x != v.0 && y == v.1 {
                    let diff = v.0.abs_diff(x);
                    if [
                        self.get(x, y),
                        self.get(x, y + diff),
                        self.get(x + diff, y),
                        self.get(x + diff, y + diff),
                    ]
                    .iter()
                    .all(|x| match x {
                        None => false,
                        Some(x) => *x == '#',
                    }) {
                        squares += 1;
                    }
                }
            }
        }
        squares
    }
    fn find_rotated_squares(&self, trees: Vec<(usize, usize)>) -> usize {
        let mut squares = 0;
        for i in 0..trees.len() {
            let tree = trees[i];
            let (x, y) = tree;
            for v in &trees[i + 1..] {
                let diff_x = v.0 as i32 - x as i32;
                let diff_y = v.1 as i32 - y as i32;
                if diff_x > 0 && diff_y >= 0 {
                    if let (Ok(x3), Ok(y3), Ok(x4), Ok(y4)) = (
                        usize::try_from(v.0 as i32 - diff_y),
                        usize::try_from(v.1 as i32 + diff_x),
                        usize::try_from(x as i32 - diff_y),
                        usize::try_from(y as i32 + diff_x),
                    ) {
                        if [
                            self.get(x, y),
                            self.get(v.0, v.1),
                            self.get(x3, y3),
                            self.get(x4, y4),
                        ]
                        .iter()
                        .all(|x| match x {
                            None => false,
                            Some(x) => *x == '#',
                        }) {
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares
    }
}
impl Index<(usize, usize)> for Matrix {
    type Output = char;

    fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
        &self.data[y * self.cols + x]
    }
}

impl Iterator for Matrix {
    type Item = (usize, usize, char);

    fn next(&mut self) -> Option<Self::Item> {
        match self.data.get(self.current_iter) {
            Some(n) => {
                let iter = self.current_iter;
                let row = iter / self.cols();
                let col = iter - (row * self.cols);
                self.current_iter += 1;
                Some((col, row, *n))
            }
            None => None,
        }
    }
}
