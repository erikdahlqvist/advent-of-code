use std::{collections::HashSet, fs, time::Instant};

fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let buttons: Vec<&str> = input.split(|c| c == '[' || c == ']').filter(|s| !s.is_empty() && *s != " ").collect();

    let mut found_numbers = HashSet::new();
    microwave_sum("0", &buttons,0, 3, &mut found_numbers);
    let result: u32 = found_numbers.iter().sum();
    println!("part 1: {result}");

    // Part 2
    let mut found_numbers = HashSet::new();
    microwave_sum_p2("0", &buttons, &mut found_numbers);
    let result: u32 = found_numbers.iter().sum();
    println!("part 2: {result}");


    println!("Time {:#?}", now.elapsed());
}

fn press_button(button: &str, current: &str) -> String {
    if button.parse::<u32>().is_ok() {
        return format!("{current}{button}");
    } else if current.is_empty() {
        return String::from('0');
    } else if button.starts_with('*') {
        let num = current.parse::<u32>().unwrap();
        let factor = button[1..].parse::<u32>().unwrap();

        return (num * factor).to_string();
    } else if button.starts_with('/') {
        let num = current.parse::<u32>().unwrap();
        let denominator = button[1..].parse::<u32>().unwrap();

        return (num / denominator).to_string();
    } else if button.contains("->") {
        let (from, to) = button.split_once("->").unwrap();
        return current.replace(from, to);
    } else if button == "oct" {
        return format!("{:o}", current.parse::<u32>().unwrap());
    } // bksp
    return current[0..current.len() - 1].to_string();
}

fn microwave_sum(result: &str, buttons: &Vec<&str>, current_depth: u32, max_depth: u32, found: &mut HashSet<u32>) {
    if current_depth >= max_depth { return; }
    buttons.iter().for_each(|&button| {
        let new_result = press_button(button, result);
        found.insert(new_result.parse().unwrap_or_default());
        microwave_sum(&new_result, buttons, current_depth + 1, max_depth, found);
    });
}

fn microwave_sum_p2(result: &str, buttons: &Vec<&str>, found: &mut HashSet<u32>) {
    buttons.iter().for_each(|&button| {
        let new_result = press_button(button, result);
        if new_result.parse::<u32>().unwrap_or_default().to_string().len() <= 4 {
            found.insert(new_result.parse().unwrap_or_default()).then(|| microwave_sum_p2(&new_result, buttons, found));
        }
    });
}