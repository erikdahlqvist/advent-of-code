use std::{collections::HashSet, fs, time::Instant};

use crate::Piece::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Piece {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Vertical,
    Horizontal,
    Obstruction,
    Damaged,
}

fn char_to_piece(char: char) -> Piece {
    match char {
        'F' => TopLeft,
        '7' => TopRight,
        'L' => BottomLeft,
        'J' => BottomRight,
        '|' => Vertical,
        '-' => Horizontal,
        '#' => Obstruction,
        _ => Damaged,
    }
}

fn main() {
    let now = Instant::now();

    let input = fs::read_to_string("input.txt").expect("Couldn't read file");

    let mut grid: Vec<Vec<Vec<Piece>>> = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| {
                    let c = char_to_piece(c);
                    if c != Damaged {
                        return Vec::from([c]);
                    }
                    return Vec::from([
                        TopLeft,
                        TopRight,
                        BottomLeft,
                        BottomRight,
                        Vertical,
                        Horizontal,
                    ]);
                })
                .collect()
        })
        .collect();

    let grid2: Vec<Vec<Piece>> = grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|possible| {
                    if possible.len() == 1 {
                        return possible[0];
                    }
                    return Damaged;
                })
                .collect()
        })
        .collect();

    // This is temp
    for _ in 0..15 {
        for y in 0..grid.len() {
            for x in 0..grid.len() {
                thing(x, y, &mut grid);
            }
        }

        for y in 0..grid.len() {
            for x in 0..grid.len() {
                let piece = neighbors(x, y, &grid);
                if let Some(piece) = piece {
                    grid[y][x] = vec![piece];
                }
            }
        }
    }

    let result = time(&grid);

    // Part 2

    println!("part 1: {result}");

    println!("Time {:#?}", now.elapsed());
}

fn traverse(
    x: usize,
    y: usize,
    piece: Piece,
    grid: &Vec<Vec<Piece>>,
    visited: &mut HashSet<(usize, usize, Piece)>,
) -> Option<bool> {
    if grid[y][x] != Damaged && grid[y][x] != piece {
        return None;
    }
    if visited.contains(&(x, y, piece)) {
        return None;
    }
    visited.insert((x, y, piece));
    return None;
}

fn time(grid: &Vec<Vec<Vec<Piece>>>) -> usize {
    (0..grid.len())
        .map(|y| {
            (0..grid[y].len())
                .map(|x| {
                    if grid[y][x].len() == 1 {
                        return match grid[y][x][0] {
                            Vertical => 2,
                            Horizontal => 3,
                            TopLeft => 5,
                            TopRight => 7,
                            BottomLeft => 11,
                            BottomRight => 13,
                            _ => 0,
                        } * (1 + y + x * 1000);
                    }
                    0
                })
                .sum::<usize>()
        })
        .sum()
}

fn thing(x: usize, y: usize, grid: &mut Vec<Vec<Vec<Piece>>>) {
    let item_len = grid[y][x].len();

    if x == 0
        || !(grid[y][x - 1].contains(&TopLeft)
            || grid[y][x - 1].contains(&BottomLeft)
            || grid[y][x - 1].contains(&Horizontal))
    {
        grid[y][x].retain(|&p| p != TopRight && p != BottomRight && p != Horizontal);
    }
    if y == 0
        || !(grid[y - 1][x].contains(&TopLeft)
            || grid[y - 1][x].contains(&TopRight)
            || grid[y - 1][x].contains(&Vertical))
    {
        grid[y][x].retain(|&p| p != BottomRight && p != BottomLeft && p != Vertical);
    }
    if x == grid[y].len() - 1
        || !(grid[y][x + 1].contains(&TopRight)
            || grid[y][x + 1].contains(&BottomRight)
            || grid[y][x + 1].contains(&Horizontal))
    {
        grid[y][x].retain(|&p| p != TopLeft && p != BottomLeft && p != Horizontal);
    }
    if y == grid.len() - 1
        || !(grid[y + 1][x].contains(&BottomLeft)
            || grid[y + 1][x].contains(&BottomRight)
            || grid[y + 1][x].contains(&Vertical))
    {
        grid[y][x].retain(|&p| p != TopRight && p != TopLeft && p != Vertical);
    }

    if grid[y][x].len() != item_len {
        if x != 0 {
            thing(x - 1, y, grid);
        }
        if y != 0 {
            thing(x, y - 1, grid);
        }
        if x != grid[y].len() - 1 {
            thing(x + 1, y, grid);
        }
        if y != grid.len() - 1 {
            thing(x, y + 1, grid);
        }
    }
}

fn neighbors(x: usize, y: usize, grid: &Vec<Vec<Vec<Piece>>>) -> Option<Piece> {
    let mut a = [false; 4];
    if x != 0 {
        if grid[y][x - 1]
            .iter()
            .all(|&p| p == TopLeft || p == BottomLeft || p == Horizontal)
        {
            a[0] = true;
        }
    }
    if y != 0 {
        if grid[y - 1][x]
            .iter()
            .all(|&p| p == TopLeft || p == TopRight || p == Vertical)
        {
            a[1] = true;
        }
    }
    if x != grid[y].len() - 1 {
        if grid[y][x + 1]
            .iter()
            .all(|&p| p == TopRight || p == BottomRight || p == Horizontal)
        {
            a[2] = true;
        }
    }
    if y != grid.len() - 1 {
        if grid[y + 1][x]
            .iter()
            .all(|&p| p == BottomLeft || p == BottomRight || p == Vertical)
        {
            a[3] = true;
        }
    }

    return match a {
        [true, true, false, false] => Some(BottomRight),
        [true, false, true, false] => Some(Horizontal),
        [true, false, false, true] => Some(TopRight),
        [false, true, true, false] => Some(BottomLeft),
        [false, true, false, true] => Some(Vertical),
        [false, false, true, true] => Some(TopLeft),
        _ => None,
    };
}
