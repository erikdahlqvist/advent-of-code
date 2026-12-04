use std::{fs, time::Instant};

fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let result: usize = input.lines().map(|line| min_length(line)).sum();

    println!("part 1: {result}");

    let input: String = input.chars().filter(|&c| c != '\n').collect();
    println!("part 2: {}", min_length(&input));

    println!("Time {:#?}", now.elapsed());
}

fn min_length(line: &str) -> usize {
    for length in 1..line.len() {
        if (0..length).all(|offset| {
            let mut it = line
                .bytes()
                .skip(offset)
                .step_by(length)
                .filter(|&p| p != b'?');

            let first = it.next();
            if first.is_none() {
                return true;
            }

            it.find(|&p| p != first.unwrap()).is_none()
        }) {
            return length;
        }
    }
    return line.len();
}
