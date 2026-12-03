use std::{collections::HashMap, iter, sync::LazyLock};

use crate::utils;

const INPUT: &str = "input/day_02.txt";

static COLOR_DISTANCE: LazyLock<HashMap<char, i8>> =
    LazyLock::new(|| HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));

static INSTRUCTIONS: LazyLock<Vec<char>> = LazyLock::new(|| {
    let raw = utils::read_input_to_string(INPUT);
    raw.trim().chars().collect()
});

fn get_distance(a: &char, b: &char) -> i8 {
    let distance = (COLOR_DISTANCE.get(b).unwrap() - COLOR_DISTANCE.get(a).unwrap()).rem_euclid(6);
    if distance == 0 {
        return 6;
    }
    distance
}

fn get_further_neighbor(a: &char, map: &HashMap<&char, u16>) -> char {
    let mut neighbor = ' ';
    let mut furthest_distance = 0;
    for key in map.keys() {
        let current_distance = get_distance(a, key);
        if current_distance == 6 {
            continue;
        }
        if current_distance > furthest_distance {
            furthest_distance = current_distance;
            neighbor = **key;
        }
    }
    neighbor
}

fn reorder_instructions() -> String {
    let mut count: HashMap<&char, u16> = HashMap::new();
    for key in INSTRUCTIONS.iter() {
        *count.entry(key).or_default() += 1;
    }
    let mut instructions = String::new();
    let mut current = 'r';
    loop {
        instructions.extend(iter::repeat_n(
            current,
            usize::from(*count.get(&current).unwrap()),
        ));
        let neighbor = get_further_neighbor(&current, &count);
        count.remove(&current);
        current = neighbor;
        if count.is_empty() {
            break;
        }
    }
    instructions
}

pub fn part_1() {
    let mut current = 'r';
    let mut result: u32 = 0;
    for i in INSTRUCTIONS.iter() {
        result += get_distance(&current, i) as u32;
        current = *i;
    }
    println!("Part 1 Result: {result}")
}
pub fn part_2() {
    let instructions = reorder_instructions();
    let mut current = 'r';
    let mut result: u32 = 0;
    for i in instructions.chars() {
        result += get_distance(&current, &i) as u32;
        current = i;
    }
    println!("Part 2 Result: {result}")
}
