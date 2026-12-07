use std::{collections::HashMap, fs, time::Instant};

type Coords = (i32, i32);

const TARGET1: &str = "SHOVEL";
const TARGET2: &str = "X";

fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let mut points: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in input.lines() {
        if let Some((point, rest)) = line.split_once(" is ") {
            points
                .entry(point)
                .and_modify(|l| l.push(rest))
                .or_insert(Vec::from([rest]));
        }
    }

    println!("part 1: {:?}", find_coord(TARGET1, &points).unwrap());
    // println!("part 2: {:?}", find_coord(TARGET2, &points).unwrap());

    println!("Time {:#?}", now.elapsed());
}

fn find_coord(point: &str, points: &HashMap<&str, Vec<&str>>) -> Option<Coords> {
    let instr = points.get(point).unwrap()[0];

    if instr.starts_with("at ") {
        let (x, y) = instr[3..].split_once(',').unwrap();
        return Some((x.parse().unwrap(), y.parse().unwrap()));
    } else if instr.starts_with("between") {
        let (point1, point2) = instr[8..].split_once(" and ").unwrap();
        let (x1, y1) = find_coord(point1, points).unwrap();
        let (x2, y2) = find_coord(point2, points).unwrap();

        return Some(((x1 + x2) / 2, (y1 + y2) / 2));
    } else if let Some((coords, other_point)) = instr.split_once(" from ") {
        let (x1, y1) = coords.split_once(',').unwrap();
        let x1: i32 = x1.parse().unwrap();
        let y1: i32 = y1.parse().unwrap();

        let (x2, y2) = find_coord(other_point, points).unwrap();

        return Some((x1 + x2, y1 + y2));
    }
    None
}
