use std::{fs, time::Instant};

fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let mut lines = input.lines();
    let seed: Vec<u8> = lines.next().unwrap()[("Seed: ").len()..].bytes().collect();
    let start: usize = lines.next().unwrap()[("Password start: ").len()..]
        .parse()
        .unwrap();
    let length: usize = lines.next().unwrap()[("Password length: ").len()..]
        .parse()
        .unwrap();

    let result: String = (start..start + length)
        .map(|i| get_at(i - 1, &seed))
        .collect();
    println!("part 1: {result}");

    let result: String = (start..start + length)
        .map(|i| get_at(100000000000000 + i - 1, &seed))
        .collect();
    println!("part 2: {result}");

    println!("Time {:#?}", now.elapsed());
}

fn get_at(index: usize, seed: &Vec<u8>) -> char {
    if seed.len() > index {
        return char::from(seed[index]);
    }

    let t = index - seed.len();
    let triangle = (-(1 - (1 + 8 * t as i64).isqrt()) / 2) as usize;
    let prev_t = (triangle - 1) * (triangle) / 2 - 1;
    let offset = triangle - ((t - prev_t) % (triangle + 1));

    return get_at(triangle + offset, seed);
}
