use std::sync::LazyLock;

use crate::utils;

const INPUT: &str = "input/day_03.txt";

static TREE_POSITIONS: LazyLock<Vec<(usize, usize)>> = LazyLock::new(|| {
    let raw = utils::read_input_to_string(INPUT);
    let mut positions = Vec::new();
    for (i, line) in raw.trim().lines().enumerate() {
        for (j, point) in line.chars().enumerate() {
            if point == '#' {
                positions.push((i, j));
            }
        }
    }
    positions
});

pub fn part_1() {
    println!("Part 1 Result: {:?}", TREE_POSITIONS.iter());
}
pub fn part_2() {
    // println!("Part 1 Result: {:?}", TREE_POSITIONS);
}
