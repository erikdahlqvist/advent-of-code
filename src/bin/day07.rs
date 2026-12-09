use std::{collections::HashMap, fs, time::Instant};

use z3::{Solver, ast::Real};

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

    let mut consts: HashMap<String, (Real, Real)> = HashMap::new();
    let solver = Solver::new();

    println!(
        "part 1: {:?}",
        find_coord(TARGET1, &points, &mut consts, &solver).unwrap()
    );
    println!(
        "part 2: {:?}",
        find_coord(TARGET2, &points, &mut consts, &solver).unwrap()
    );

    println!("Time {:#?}", now.elapsed());
}

fn find_coord(
    target: &str,
    points: &HashMap<&str, Vec<&str>>,
    consts: &mut HashMap<String, (Real, Real)>,
    solver: &Solver,
) -> Option<Coords> {
    for (k, v) in points {
        consts
            .entry(k.to_string())
            .or_insert_with(|| (Real::fresh_const(k), Real::fresh_const(k)));
        for instr in v {
            if instr.starts_with("at ") {
                let (x, y) = instr.strip_prefix("at ")?.split_once(',')?;
                solver.assert(
                    consts[&k.to_string()]
                        .0
                        .eq(Real::from_rational(x.parse().unwrap(), 1)),
                );
                solver.assert(
                    consts[&k.to_string()]
                        .1
                        .eq(Real::from_rational(y.parse().unwrap(), 1)),
                );
            } else if instr.starts_with("between") {
                let (point1, point2) = instr.strip_prefix("between ")?.split_once(" and ")?;

                consts
                    .entry(point1.to_string())
                    .or_insert_with(|| (Real::fresh_const(point1), Real::fresh_const(point1)));

                consts
                    .entry(point2.to_string())
                    .or_insert_with(|| (Real::fresh_const(point2), Real::fresh_const(point2)));

                solver.assert(
                    ((&consts[point1].0 + &consts[point2].0) / Real::from_rational(2, 1))
                        .eq(&consts[&k.to_string()].0),
                );
                solver.assert(
                    ((&consts[point1].1 + &consts[point2].1) / Real::from_rational(2, 1))
                        .eq(&consts[&k.to_string()].1),
                );
            } else if let Some((coords, other_point)) = instr.split_once(" from ") {
                let (x1, y1) = coords.split_once(',')?;
                let x1 = Real::from_rational(x1.parse().unwrap(), 1);
                let y1 = Real::from_rational(y1.parse().unwrap(), 1);

                consts.entry(other_point.to_string()).or_insert_with(|| {
                    (
                        Real::fresh_const(other_point),
                        Real::fresh_const(other_point),
                    )
                });

                solver.assert((&consts[other_point].0 + x1).eq(&consts[&k.to_string()].0));
                solver.assert((&consts[other_point].1 + y1).eq(&consts[&k.to_string()].1));
            }
        }
    }

    let result = solver
        .solutions([&consts[target].0, &consts[target].1], false)
        .next()?;

    return Some((
        result[0].as_rational().unwrap().0,
        result[1].as_rational().unwrap().0,
    ));
}
