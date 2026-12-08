use std::{collections::HashMap, sync::LazyLock};

use crate::utils;

const INPUT: &str = "input/day_06.txt";

static ADJACENCY_LIST: LazyLock<HashMap<u16, Vec<u16>>> = LazyLock::new(|| {
    let raw = utils::read_input_to_string(INPUT);
    let mut map: HashMap<u16, Vec<u16>> = HashMap::new();
    for line in raw.trim().lines() {
        let (source, destinations) = line.split_once('-').unwrap_or(("", ""));
        let source = source.parse::<u16>().unwrap_or(0);
        for destination in destinations.split(',') {
            let destination = destination.parse::<u16>().unwrap_or(0);
            map.entry(source).or_default().push(destination);
            map.entry(destination).or_default().push(source);
        }
    }
    map
});

fn find_corners() -> Vec<u16> {
    ADJACENCY_LIST
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .collect()
}

pub fn part_1() {
    let corners = find_corners();
    println!("{:?}", ADJACENCY_LIST.iter().len().isqrt());
    println!("{corners:?}");
}
pub fn part_2() {}
