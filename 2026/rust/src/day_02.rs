use std::{collections::HashMap, fs, sync::LazyLock};

static COLOR_DISTANCE: LazyLock<HashMap<char, i8>> =
    LazyLock::new(|| HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));

static INSTRUCTIONS: LazyLock<Vec<char>> = LazyLock::new(|| {
    let raw = fs::read_to_string("input/day_02.txt").expect("No file found");
    raw.trim().chars().collect()
});

fn get_distance(a: &char, b: &char) -> i8 {
    let distance = (COLOR_DISTANCE.get(b).unwrap() - COLOR_DISTANCE.get(a).unwrap()).rem_euclid(6);
    if distance == 0 {
        return 6;
    }
    distance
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
pub fn part_2() {}
