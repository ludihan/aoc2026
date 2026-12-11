use std::{char, collections::HashMap};

use aoc2026::get_file;

fn distance(a: char, b: char, order: &[char]) -> usize {
    let a_idx = order.iter().position(|x| *x == a).unwrap();
    let b_idx = order.iter().position(|x| *x == b).unwrap();
    if a_idx < b_idx {
        return b_idx - a_idx;
    } else {
        return order.len() - a_idx + b_idx;
    }
}

fn rearrange(program: &[char]) -> Vec<char> {
    let mut arranged = Vec::new();
    let count = count(program);

    for c in "rvbgyo".chars() {
        if count.contains_key(&c) {
            for _ in 0..*count.get(&c).unwrap() {
                arranged.push(c)
            }
        }
    }
    arranged
}

fn count(program: &[char]) -> HashMap<char, usize> {
    let mut count = HashMap::new();
    for c in program {
        match count.get(c) {
            Some(x) => count.insert(*c, x + 1),
            None => count.insert(*c, 1),
        };
    }
    count
}

fn total_distance(program: &[char]) -> usize {
    let roygbv: Vec<_> = "roygbv".as_bytes().iter().map(|x| *x as char).collect();

    let mut sum = 0;
    for i in 1..program.len() {
        sum += distance(program[i - 1], program[i], roygbv.as_slice());
    }
    sum
}

fn main() {
    let file = get_file();
    let file = file.trim();
    let mut program: Vec<_> = file.as_bytes().iter().map(|x| *x as char).collect();
    program.append(&mut vec!['r']);

    println!("{}", total_distance(&program));

    let rearranged = rearrange(&program);
    // println!("{:?}", count(program.as_slice()));
    // println!("{rearranged:?}");
    println!("{}", total_distance(&rearranged))
}
