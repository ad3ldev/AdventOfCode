use std::{collections::HashMap, fs, sync::LazyLock};

static IDS_MAP: LazyLock<HashMap<u32, u32>> = LazyLock::new(|| {
    let raw_data = fs::read_to_string("input/day_01.txt").expect("No file found");
    let data: Vec<u32> = raw_data
        .trim()
        .split("\n")
        .map(|x| x.trim().parse().unwrap())
        .collect();
    let mut ids_map: HashMap<u32, u32> = HashMap::new();
    for i in data {
        ids_map
            .entry(i)
            .and_modify(|score| *score += 1)
            .or_insert(1);
    }
    ids_map
});

pub fn part_1() {
    let mut values: Vec<_> = IDS_MAP.iter().collect();
    values.sort_by_key(|a| a.1);
    values.reverse();

    let mut result: u32 = 1;
    for (key, _) in values.iter().take(3) {
        result *= **key;
    }
    println!("Part 1 Result is: {result}");
}

pub fn part_2() {
    let mut values: Vec<_> = IDS_MAP.iter().collect();
    values.sort_by_key(|a| a.1);

    let mut result: u32 = 1;
    for (key, _) in values.iter().take(3) {
        result *= **key;
    }
    println!("Part 2 Result is: {result}");
}
