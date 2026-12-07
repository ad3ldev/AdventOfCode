use std::{collections::HashSet, sync::LazyLock};

use crate::utils;

const INPUT: &str = "input/day_05.txt";

static BUTTONS_PUSHED: LazyLock<Vec<String>> = LazyLock::new(|| {
    utils::read_input_to_string(INPUT)
        .trim()
        .split(' ')
        .map(str::to_owned)
        .collect()
});

#[derive(Debug)]
enum Actions {
    Append { a: u8 },
    Multiply { a: u8 },
    Divide { a: u8 },
    Replace { a: u8, b: u8 },
    Oct,
    Backspace,
    None,
}

fn button_pressed(input: &str) -> Actions {
    if !(input.starts_with('[') && input.ends_with(']')) {
        return Actions::None;
    }
    let value = input
        .chars()
        .filter(|c| *c != '[' && *c != ']')
        .collect::<String>();
    if let Ok(x) = value.trim().parse::<u8>() {
        return Actions::Append { a: x };
    } else if let Ok(x) = value
        .chars()
        .filter(|c| *c != '*')
        .collect::<String>()
        .parse::<u8>()
    {
        return Actions::Multiply { a: x };
    } else if let Ok(x) = value
        .chars()
        .filter(|c| *c != '/')
        .collect::<String>()
        .parse::<u8>()
    {
        return Actions::Divide { a: x };
    } else if value.eq("oct") {
        return Actions::Oct;
    } else if value.contains("bksp") {
        return Actions::Backspace;
    } else if let Some((left, right)) = value.split_once("->") {
        match (left.trim().parse::<u8>(), right.trim().parse::<u8>()) {
            (Ok(a), Ok(b)) => {
                return Actions::Replace { a, b };
            }
            _ => {
                return Actions::None;
            }
        }
    };
    Actions::None
}

fn perform_button(current: &String, action: &Actions) -> u32 {
    let mut result = String::from(current);
    match action {
        Actions::Append { a } => {
            if current.eq("0") {
                result = result.replace("0", &a.to_string());
            } else {
                result.push_str(&a.to_string());
            }
        }
        Actions::Multiply { a } => {
            let mut value = result.trim().parse::<u32>().unwrap_or(0);
            value *= *a as u32;
            result = value.to_string();
        }
        Actions::Divide { a } => {
            let mut value = result.trim().parse::<u32>().unwrap_or(0);
            value /= *a as u32;
            result = value.to_string();
        }
        Actions::Replace { a, b } => {
            result = result.replace(&a.to_string(), &b.to_string());
        }
        Actions::Oct => {
            let value = result.parse::<u32>().unwrap_or(0);
            result = format!("{:o}", value);
        }
        Actions::Backspace => {
            result.pop();
            if result.is_empty() {
                result.push('0');
            }
        }
        Actions::None => {}
    };
    if result.len() > 4 {
        return current.parse::<u32>().unwrap_or(0);
    }
    result.parse::<u32>().unwrap_or(0)
}

fn get_visited_values(
    seen: &mut HashSet<u32>,
    current: String,
    depth: usize,
    max_depth: Option<usize>,
) {
    if let Some(max) = max_depth
        && depth > max
    {
        return;
    }
    for button in BUTTONS_PUSHED.iter() {
        let new_value = perform_button(&current, &button_pressed(button));
        if current.eq(&new_value.to_string()) {
            continue;
        }
        let is_new = seen.insert(new_value);
        if max_depth.is_none() && !is_new {
            continue;
        }
        get_visited_values(seen, new_value.to_string(), depth + 1, max_depth);
    }
}

pub fn part_1() {
    let start = String::from("0");
    let mut seen = HashSet::from([0]);
    get_visited_values(&mut seen, start, 1, Some(3));
    println!("Part 1: {}", seen.iter().sum::<u32>())
}
pub fn part_2() {
    let start = String::from("0");
    let mut seen = HashSet::from([0]);
    get_visited_values(&mut seen, start, 1, None);
    println!("Part 2: {}", seen.iter().sum::<u32>())
}
