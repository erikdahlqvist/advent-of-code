use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet}, fs, time::Instant};

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let regions = input.split("\n\n");

    let result: u64 = regions.clone().map(|region| {
        let map: Vec<Vec<u8>> = region.lines().map(|line| line.bytes().collect()).collect();
        find_all(&map, b'@').iter().map(|&(x, y)| {
            let mut visited = HashMap::new();
            traverse(x, y, &map, &mut visited, 0).unwrap()
        }).sum::<u64>()
    }).product();
    println!("part 1: {result}");

    let result: u64 = regions.map(|region| traverse2(&region.lines().map(|line| line.bytes().collect()).collect()).unwrap()).product();
    println!("part 2: {result}"); 
    println!("Time {:#?}", now.elapsed());
}

fn traverse(x: usize, y: usize, map: &Vec<Vec<u8>>, visited: &mut HashMap<(usize, usize), u64>, depth: u64) -> Option<u64> {
    if map[y][x] == b'#' || visited.contains_key(&(x,y)) && visited[&(x, y)] <= depth {
        return None;
    }
    visited.entry((x, y)).and_modify(|v| *v = depth).or_insert(depth);

    if map[y][x] == b'S' {
        return Some(depth);
    }
    
    let left = traverse(x - 1, y, map, visited, depth + 1);
    let right = traverse(x + 1, y, map, visited, depth + 1);
    let up = traverse(x, y - 1, map, visited, depth + 1);
    let down = traverse(x, y + 1, map, visited, depth + 1);

    let directions = [left, right, up, down];
    return directions.iter().flatten().cloned().min()
}

fn find_all(map: &Vec<Vec<u8>>, byte: u8) -> Vec<(usize, usize)> {
    (0..map.len()).flat_map(|y| (0..map[y].len()).filter_map(move |x|
        if map[y][x] == byte {
            Some((x, y))
        } else {
            None
        })
    ).collect()
}

fn heuristic(positions: &Vec<(usize, usize)>, shelters: &HashSet<(usize, usize)>) -> u64 {
    positions.iter().map(|&(x1, y1)| {
        shelters.iter().map(|&(x2, y2)| {
            x1.abs_diff(x2) + y1.abs_diff(y2)
        }).min().unwrap()
    }).max().unwrap() as u64
}

fn traverse2(map: &Vec<Vec<u8>>) -> Option<u64> {
    let positions = find_all(&map, b'@');
    let shelters: HashSet<(usize, usize)> = HashSet::from_iter(find_all(&map, b'S'));

    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();

    let h = heuristic(&positions, &shelters);

    visited.insert(positions.clone());
    queue.push(Reverse((h, 0, positions)));

    while let Some(Reverse((_, depth, positions))) = queue.pop() {
        if positions.iter().all(|position| shelters.contains(position)) {
            return Some(depth);
        }

        [Direction::Left, Direction::Right, Direction::Up, Direction::Down].iter().for_each(|&direction| {
            let next_positions = move_robots(direction, &positions, map);

            if visited.insert(next_positions.clone()) {
                let next_depth = depth + 1;
                let h = heuristic(&next_positions, &shelters);

                queue.push(Reverse((next_depth + h, next_depth, next_positions)));
            }
        });
    }

    None
}


fn move_robots(direction: Direction, positions: &Vec<(usize, usize)>, map: &Vec<Vec<u8>>) -> Vec<(usize, usize)> {
    positions.iter().map(|&(x, y)| {
        let (nx, ny) = match direction {
            Direction::Up => (x, y - 1),
            Direction::Down => (x, y + 1),
            Direction::Left => (x - 1, y),
            Direction::Right => (x + 1, y),
        };

        if map[ny][nx] == b'#' {
            (x, y)
        } else {
            (nx, ny)
        }
    }).collect()
}