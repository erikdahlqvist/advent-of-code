use std::{collections::HashSet, fs, time::Instant};
fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let mut result = 2026;
    for instruction in input.lines() {
        result = parser(instruction, result);
    }
    println!("part 1: {result}");

    
    let instructions: Vec<&str> = input.lines().rev().collect();
    let mut result: HashSet<i64> = HashSet::new();
    for r in part2(2026, 0, &instructions) {
        let mut acc = r;
        for instruction in input.lines() {
            acc = parser(instruction, acc);
        }
        if acc == 2026 {
            result.insert(r);
        }
    }
    println!("part 2: {}", result.len());

    println!("Time {:#?}", now.elapsed());
}

fn parser(instruction: &str, acc: i64) -> i64 {
    let instruction = instruction.strip_prefix("acc = ").unwrap();
    if instruction.contains(" if ") {
        let (instruction, condition) = instruction.split_once(" if ").unwrap();

        let condition_terms: Vec<&str> = condition.split(' ').collect();
        let num: i64 = condition_terms[2].parse().unwrap();
        match condition_terms[1] {
            ">" => {
                if acc > num {
                    let terms: Vec<&str> = instruction.split(' ').collect();
                    return parse_math_operation(&terms, acc);
                }
            },
            "<" => {
                if acc < num {
                    let terms: Vec<&str> = instruction.split(' ').collect();
                    return parse_math_operation(&terms, acc);
                }
            }
            _ => panic!("Invalid operation"),
        };

        return acc;
    }

    let terms: Vec<&str> = instruction.split(' ').collect();
    return parse_math_operation(&terms, acc);
}

fn parse_math_operation(terms: &Vec<&str>, acc: i64) -> i64 {
    match terms[1] {
        "+" => 
            if terms[0] == "acc" {
                acc + terms[2].parse::<i64>().unwrap()
            } else {
                acc + terms[0].parse::<i64>().unwrap()
            },
        "-" =>
            if terms[0] == "acc" {
                acc - terms[2].parse::<i64>().unwrap()
            } else {
                terms[0].parse::<i64>().unwrap() - acc
            },
        _ => panic!("Invalid operation"),
    }
}

fn part2(start: i64, index: usize, instructions: &Vec<&str>) -> Vec<i64> {
    if index > instructions.len() - 1 {
        return vec![start];
    }

    let instruction = instructions[index].strip_prefix("acc = ").unwrap();

    let mut result = vec![];

    if instruction.contains(" if ") {
        result = part2(start, index + 1, instructions);
    }

    let terms: Vec<&str> = instruction.split(' ').collect();
    let new_start = reverse_math_operation(&terms, start);

    result = [result, part2(new_start, index + 1, instructions)].concat();
    result
}

fn reverse_math_operation(terms: &Vec<&str>, acc: i64) -> i64 {
    match terms[1] {
        "+" => 
            if terms[0] == "acc" {
                acc - terms[2].parse::<i64>().unwrap()
            } else {
                acc - terms[0].parse::<i64>().unwrap()
            },
        "-" =>
            if terms[0] == "acc" {
                acc + terms[2].parse::<i64>().unwrap()
            } else {
                terms[0].parse::<i64>().unwrap() - acc
            },
        _ => panic!("Invalid operation"),
    }
}