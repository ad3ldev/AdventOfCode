use std::{collections::HashMap, sync::LazyLock};

use crate::utils;

const INPUT: &str = "input/day_01.txt";

static IDS_COUNTS: LazyLock<Vec<(u16, u16)>> = LazyLock::new(|| {
    let raw = utils::read_input_to_string(INPUT);
    let mut counts: HashMap<u16, u16> = HashMap::new();
    for line in raw.trim().lines() {
        let id = line.trim().parse().expect("invalid id");
        *counts.entry(id).or_default() += 1;
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_unstable_by_key(|&(id, count)| (count, id));
    sorted
});

pub fn multiply<'a>(pairs: impl Iterator<Item = &'a (u16, u16)>) -> u32 {
    pairs.take(3).map(|&(id, _)| u32::from(id)).product()
}

pub fn part_1() {
    let result = multiply(IDS_COUNTS.iter().rev());
    println!("Part 1 Result is: {result}");
}

pub fn part_2() {
    let result = multiply(IDS_COUNTS.iter());
    println!("Part 2 Result is: {result}");
}
