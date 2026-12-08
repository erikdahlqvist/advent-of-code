use std::{fs, time::Instant};

fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let mut lines = input.lines();
    let mut seed: Vec<u8> = lines.next().unwrap()[("Seed: ").len()..].bytes().collect();
    let start: usize = lines.next().unwrap()[("Password start: ").len()..].parse().unwrap();
    let length: usize = lines.next().unwrap()[("Password length: ").len()..].parse().unwrap();

    let mut i = 0;
    while seed.len() < start + length {
        let copied: Vec<u8> = seed[i..=i+i].iter().rev().copied().collect();
        seed.extend(copied);
        i += 1;
    }

    let result = str::from_utf8(&seed[start-1..start+length-1]).unwrap();

    println!("part 1: {}", result);

    println!("Time {:#?}", now.elapsed());
}