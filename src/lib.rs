use std::{
    env::{self},
    fs,
};

pub fn get_file(file: Option<&str>) -> String {
    let path = file.map(String::from).unwrap_or_else(|| {
        env::args()
            .nth(1)
            .expect("failed to take input file as argument")
    });
    fs::read_to_string(path).unwrap()
}
