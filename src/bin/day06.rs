use std::{
    collections::{HashMap, VecDeque, hash_map::Entry},
    fs,
    time::Instant,
};

const ID1: (i32, i32) = (47, 30);
const ID2: (i32, i32) = (29, 59);

const TARGET: u32 = 2026;

fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let mut lights: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines() {
        let (light, conns) = line.split_once('-').unwrap();
        let light = light.parse::<u32>().unwrap();
        let mut connections: Vec<u32> = conns
            .split(',')
            .map(|c| c.parse::<u32>().unwrap())
            .collect();

        for &conn in &connections {
            lights
                .entry(conn)
                .and_modify(|c| c.push(light))
                .or_insert(Vec::from([light]));
        }
        lights
            .entry(light)
            .and_modify(|c| c.append(&mut connections))
            .or_insert(connections);
    }

    let mut depth = 0;
    while lights.len() > 1 {
        let removal_list: Vec<u32> = lights
            .iter()
            .filter_map(|(&key, value)| {
                if value.len() <= 2 {
                    if value.len() == 1 {
                        depth += 1;
                    }
                    return Some(key);
                }
                return None;
            })
            .collect();

        for remove in &removal_list {
            lights.remove(remove);
        }

        for value in lights.values_mut() {
            value.retain(|v| !removal_list.contains(v));
        }
    }

    depth /= 4;

    let result = lights.keys().next().unwrap();

    println!("part 1: {result}");

    let mut lights: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines() {
        let (light, conns) = line.split_once('-').unwrap();
        let light = light.parse::<u32>().unwrap();
        let mut connections: Vec<u32> = conns
            .split(',')
            .map(|c| c.parse::<u32>().unwrap())
            .collect();

        for &conn in &connections {
            lights
                .entry(conn)
                .and_modify(|c| c.push(light))
                .or_insert(Vec::from([light]));
        }
        lights
            .entry(light)
            .and_modify(|c| c.append(&mut connections))
            .or_insert(connections);
    }

    let corners: &Vec<(&u32, &Vec<u32>)> = &lights.iter().filter(|(_, v)| v.len() == 2).collect();
    let mut map: Vec<Vec<u32>> = vec![vec![0; depth * 2 + 1]; depth * 2 + 1];

    map[0][0] = *corners[0].0;

    for corner in corners.iter().skip(1) {
        let path = distance(map[0][0], *corner.0, &lights).unwrap();

        if path.len() == map.len() {
            if map[0][depth * 2] == 0 {
                map[0] = path;
                continue;
            }
            path.iter()
                .enumerate()
                .for_each(|(i, &light)| map[i][0] = light);
        }
    }

    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if map[i][j] == 0 {
                let up = map[i - 1][j];
                let left = map[i][j - 1];
                let left_up = map[i - 1][j - 1];

                for &light in lights.get(&up).unwrap() {
                    if light != left_up && lights.get(&left).unwrap().contains(&light) {
                        map[i][j] = light;
                    }
                }
            }
        }
    }

    let diff_y1 = ID1.0 - ID2.0;
    let diff_x1 = ID1.1 - ID2.1;

    let transposed_map: Vec<Vec<u32>> = (0..map[0].len())
        .map(|c| (0..map.len()).map(|r| map[r][c]).collect())
        .collect();
    let reverse_map = reverse_rows(&map);
    let transposed_reversed_map = reverse_rows(&transposed_map);

    let candidates = [
        &map,
        &transposed_map,
        &reverse_map,
        &reverse_cols(&map),
        &transposed_reversed_map,
        &reverse_cols(&transposed_map),
        &reverse_cols(&reverse_map),
        &reverse_cols(&transposed_reversed_map),
    ];

    let (mut id1, mut id_target) = ((0, 0), (0, 0));
    let mut id2;
    for candidate in candidates {
        (id1, id2, id_target) = find_ids(&candidate);
        let diff_y2 = id1.0 as i32 - id2.0 as i32;
        let diff_x2 = id1.1 as i32 - id2.1 as i32;
        if diff_y1 == diff_y2 && diff_x1 == diff_x2 {
            break;
        }
    }

    let diff_x = ID1.1 - id1.1 as i32;
    let diff_y = ID1.0 - id1.0 as i32;

    println!(
        "part 2: {}, {}",
        diff_y + id_target.0 as i32,
        diff_x + id_target.1 as i32
    );

    println!("Time {:#?}", now.elapsed());
}

fn reverse_rows(input: &Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    input
        .iter()
        .map(|row| row.iter().rev().copied().collect())
        .collect()
}

fn reverse_cols(input: &Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    input.iter().rev().cloned().collect()
}

fn find_ids(map: &Vec<Vec<u32>>) -> ((usize, usize), (usize, usize), (usize, usize)) {
    let mut id1 = (0, 0);
    let mut id2 = (0, 0);
    let mut id_target = (0, 0);
    for i in 0..map.len() {
        for j in 0..map.len() {
            if map[i][j] == 1 {
                id1 = (i, j);
            } else if map[i][j] == 2 {
                id2 = (i, j);
            } else if map[i][j] == TARGET {
                id_target = (i, j)
            }
        }
    }

    return (id1, id2, id_target);
}

fn distance(from: u32, to: u32, lights: &HashMap<u32, Vec<u32>>) -> Option<Vec<u32>> {
    let mut visited = HashMap::new();
    let mut queue = VecDeque::new();

    visited.insert(from, None::<u32>);
    queue.push_back(from);

    while let Some(current) = queue.pop_front() {
        if current == to {
            let mut path = vec![to];
            let mut node = to;

            while let Some(Some(parent)) = visited.get(&node) {
                path.push(*parent);
                node = *parent;
            }

            path.reverse();
            return Some(path);
        }

        if let Some(neighbors) = lights.get(&current) {
            neighbors.iter().for_each(|&next| {
                if let Entry::Vacant(entry) = visited.entry(next) {
                    entry.insert(Some(current));
                    queue.push_back(next);
                }
            });
        }
    }

    None
}
