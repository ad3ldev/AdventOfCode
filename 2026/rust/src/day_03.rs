use std::{collections::HashSet, sync::LazyLock};

use crate::utils;

const INPUT: &str = "input/day_03.txt";

static TREE_POSITIONS: LazyLock<(usize, Vec<(usize, usize)>)> = LazyLock::new(|| {
    let raw = utils::read_input_to_string(INPUT);
    let mut positions = Vec::new();
    let size = raw.trim().lines().count();
    for (i, line) in raw.trim().lines().enumerate() {
        if !line.contains('#') {
            continue;
        }
        for (j, point) in line.chars().enumerate() {
            if point == '#' {
                positions.push((i, j));
            }
        }
    }
    (size, positions)
});

fn find_squares() -> u32 {
    let mut squares: u32 = 0;
    for (i, start) in TREE_POSITIONS.1.iter().enumerate() {
        for point in TREE_POSITIONS.1[i + 1..].iter() {
            if point.0 > start.0 {
                break;
            }
            let a = start;
            let b = point;
            let length = b.1.abs_diff(a.1);
            if length != 0 {
                let target_c = (a.0 + length, a.1 + length);
                let target_d = (a.0 + length, a.1);
                let c = TREE_POSITIONS.1.iter().find(|p| **p == target_c);
                let d = TREE_POSITIONS.1.iter().find(|p| **p == target_d);
                if c.is_some() && d.is_some() {
                    squares += 1
                }
            }
        }
    }
    squares
}

fn any_find_squares() -> u32 {
    let mut squares: u32 = 0;
    let mut seen: HashSet<Vec<(usize, usize)>> = HashSet::new();
    for (i, start) in TREE_POSITIONS.1.iter().enumerate() {
        for point in TREE_POSITIONS.1[i + 1..].iter() {
            let a = start;
            let b = point;
            let length = (b.0.abs_diff(a.0), b.1.abs_diff(a.1));
            if b.1 > a.1 {
                if a.1 < length.0 {
                    continue;
                }
                let target_c = ((a.0 + length.1), a.1.abs_diff(length.0));
                let target_d = ((b.0 + length.1), b.1.abs_diff(length.0));
                let c = TREE_POSITIONS.1.iter().find(|p| **p == target_c);
                let d = TREE_POSITIONS.1.iter().find(|p| **p == target_d);
                if c.is_some() && d.is_some() {
                    let mut item: Vec<_> = vec![*a, *b, *c.unwrap(), *d.unwrap()]
                        .into_iter()
                        .collect::<HashSet<_>>()
                        .into_iter()
                        .collect();
                    item.sort();
                    if seen.insert(item.clone()) && item.len() == 4 {
                        squares += 1
                    }
                }
            }
        }
    }
    squares
}

pub fn part_1() {
    println!("Part 1 Result: {}", find_squares());
}
pub fn part_2() {
    println!("Part 2 Result: {}", any_find_squares());
}
