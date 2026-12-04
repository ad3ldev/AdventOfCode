use std::{collections::HashSet, sync::LazyLock};

use crate::utils;

const INPUT: &str = "input/day_03.txt";

static TREE_POSITIONS: LazyLock<Vec<(usize, usize)>> = LazyLock::new(|| {
    utils::read_input_to_string(INPUT)
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, ch)| ch == '#')
                .map(move |(j, _)| (i, j))
        })
        .collect()
});
static POINTS_SET: LazyLock<HashSet<(usize, usize)>> =
    LazyLock::new(|| TREE_POSITIONS.iter().copied().collect());

fn find_squares() -> u32 {
    let mut squares: u32 = 0;
    for (i, start) in TREE_POSITIONS.iter().enumerate() {
        for point in TREE_POSITIONS[i + 1..].iter() {
            if point.0 > start.0 {
                break;
            }
            let a = start;
            let b = point;
            let length = b.1.abs_diff(a.1);
            if length != 0 {
                let target_c = (a.0 + length, a.1 + length);
                let target_d = (a.0 + length, a.1);
                if POINTS_SET.contains(&target_c) && POINTS_SET.contains(&target_d) {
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
    for (i, start) in TREE_POSITIONS.iter().enumerate() {
        for point in TREE_POSITIONS[i + 1..].iter() {
            let a = start;
            let b = point;
            let length = (b.0.abs_diff(a.0), b.1.abs_diff(a.1));
            if b.1 > a.1 {
                if a.1 < length.0 {
                    continue;
                }
                let target_c = ((a.0 + length.1), a.1.abs_diff(length.0));
                let target_d = ((b.0 + length.1), b.1.abs_diff(length.0));
                if POINTS_SET.contains(&target_c) && POINTS_SET.contains(&target_d) {
                    let mut item = vec![*a, *b, target_c, target_d];
                    item.sort();
                    item.dedup();
                    if item.len() == 4 && seen.insert(item) {
                        squares += 1;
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
