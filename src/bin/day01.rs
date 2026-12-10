use aoc2026::get_file;
use std::collections::HashMap;

fn main() {
    let file = get_file(None);
    let file: Vec<_> = file
        .trim()
        .split('\n')
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    let mut most_common: HashMap<i32, i32> = HashMap::new();
    for n in &file {
        match most_common.get(n) {
            Some(value) => most_common.insert(*n, value + 1),
            None => most_common.insert(*n, 0),
        };
    }
    let mut sorted: Vec<_> = most_common.into_iter().collect();
    sorted.sort_by_key(|entry| entry.1);
    sorted.reverse();
    let result = sorted
        .iter()
        .take(3)
        .map(|x| x.0)
        .reduce(|acc, x| acc * x)
        .unwrap();

    println!("{}", &result);
    sorted.reverse();
    let result = sorted
        .into_iter()
        .take(3)
        .map(|x| x.0)
        .reduce(|acc, x| acc * x)
        .unwrap();

    println!("{}", &result);
}
