use std::sync::LazyLock;

use crate::utils;

const INPUT: &str = "input/day_03.txt";

static TREE_POSITIONS: LazyLock<Vec<(usize, usize)>> = LazyLock::new(|| {
    let raw = utils::read_input_to_string(INPUT);
    let mut positions = Vec::new();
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
    positions
});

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
                let c = TREE_POSITIONS.iter().find(|p| **p == target_c);
                let d = TREE_POSITIONS.iter().find(|p| **p == target_d);
                if c.is_some() && d.is_some() {
                    squares += 1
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
    // println!("Part 1 Result: {:?}", TREE_POSITIONS);
}
