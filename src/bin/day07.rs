use std::{collections::HashMap, fs, time::Instant};

use z3::{Solver, ast::Int};

type Coords = (i64, i64);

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
    println!("part 2: {:?}", find_coord(TARGET2, &points).unwrap());

    println!("Time {:#?}", now.elapsed());
}

fn find_coord(target: &str, points: &HashMap<&str, Vec<&str>>) -> Option<Coords> {
    let mut consts_x: HashMap<&str, Int> = HashMap::new();
    let mut consts_y: HashMap<&str, Int> = HashMap::new();

    let solver_x = Solver::new();
    let solver_y = Solver::new();
    for (k, v) in points {
        if !consts_x.contains_key(k) {
            let cx = Int::fresh_const(k);
            consts_x.insert(k, cx);
            let cy = Int::fresh_const(k);
            consts_y.insert(k, cy);
        }
        for instr in v {
            if instr.starts_with("at ") {
                let (x, y) = instr[3..].split_once(',').unwrap();
                solver_x.assert(consts_x[k].eq(x.parse::<i64>().unwrap()));
                solver_y.assert(consts_y[k].eq(y.parse::<i64>().unwrap()));
            } else if instr.starts_with("between") {
                let (point1, point2) = instr[8..].split_once(" and ").unwrap();

                if !consts_x.contains_key(point1) {
                    let cx = Int::fresh_const(point1);
                    consts_x.insert(point1, cx);
                    let cy = Int::fresh_const(point1);
                    consts_y.insert(point1, cy);
                }

                if !consts_x.contains_key(point2) {
                    let cx = Int::fresh_const(point2);
                    consts_x.insert(point2, cx);
                    let cy = Int::fresh_const(point2);
                    consts_y.insert(point2, cy);
                }

                solver_x.assert(((consts_x[point1].clone() + consts_x[point2].clone()) / 2).eq(consts_x[k].clone()));
                solver_y.assert(((consts_y[point1].clone() + consts_y[point2].clone()) / 2).eq(consts_y[k].clone()));
            } else if let Some((coords, other_point)) = instr.split_once(" from ") {
                let (x1, y1) = coords.split_once(',').unwrap();
                let x1: i32 = x1.parse().unwrap();
                let y1: i32 = y1.parse().unwrap();

                if !consts_x.contains_key(other_point) {
                    let cx = Int::fresh_const(other_point);
                    consts_x.insert(other_point, cx);
                    let cy = Int::fresh_const(other_point);
                    consts_y.insert(other_point, cy);
                }

                solver_x.assert((consts_x[other_point].clone() + x1).eq(consts_x[k].clone()));
                solver_y.assert((consts_y[other_point].clone() + y1).eq(consts_y[k].clone()));
            }
        }
    }

    let mut x = 0;
    for s in solver_x.solutions([consts_x[target].clone()], false) {
        x = s[0].as_i64().unwrap();
        println!("x: {:?}", s[0]);
    }

    let mut y = 0;
    for s in solver_y.solutions([consts_y[target].clone()], false) {
        y = s[0].as_i64().unwrap();
        println!("y: {:?}", s[0]);
    }

    return Some((x, y));
}
