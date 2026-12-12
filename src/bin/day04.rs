use aoc2026::get_file;

fn main() {
    let file = get_file();
    let file = file.trim();
    let file = file.lines().collect::<Vec<_>>();
    println!("{:?}", file);
    number_instructions(file.iter().nth(0).unwrap());
}

fn number_instructions(barcode: &str) -> usize {
    let a = barcode.chars().collect::<Vec<_>>();
    let b = a.chunks(2).collect::<Vec<_>>();
    println!("{b:?}");
    0
}
