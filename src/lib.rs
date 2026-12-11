use std::fs;

pub fn get_file() -> String {
    fs::read_to_string("input").expect("failed to take input file as argument")
}
