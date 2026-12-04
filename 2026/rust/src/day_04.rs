use std::sync::LazyLock;

use crate::utils;

const INPUT: &str = "input/day_04.txt";

static LINES: LazyLock<String> = LazyLock::new(|| utils::read_input_to_string(INPUT));

fn find_smallest_stamp(line: &str) -> usize {
    let mut unique_chars: Vec<char> = line.chars().filter(|c| *c != '?').collect();
    unique_chars.sort();
    unique_chars.dedup();
    if unique_chars.len() <= 1 {
        return 1;
    }
    let chars: Vec<char> = line.chars().collect();
    'size: for i in unique_chars.len().min(1)..=line.len() {
        for col in 0..i {
            let mut seen: Option<char> = None;
            for chunk in chars.chunks(i) {
                match chunk.get(col) {
                    None | Some('?') => {}
                    Some(&c) => match seen {
                        None => seen = Some(c),
                        Some(s) if s != c => continue 'size, // clash
                        Some(_) => {}
                    },
                }
            }
        }
        return i;
    }
    0
}

pub fn part_1() {
    let mut result = 0;
    let lines = LINES
        .trim()
        .lines()
        .map(String::from)
        .collect::<Vec<String>>();
    for line in lines.iter() {
        result += find_smallest_stamp(line);
    }
    println!("Part 1: {result}")
}
pub fn part_2() {
    let mut result = 0;
    let line = LINES.trim().lines().map(String::from).collect::<String>();
    result += find_smallest_stamp(&line);
    println!("Part 2: {result}");
}
