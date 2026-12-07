use std::sync::LazyLock;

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

fn perform_button(current: &String, action: &Actions) -> String {
    let mut result = String::new();
    match action {
        Actions::Append { a } => {
            if current == "0" {
                result = current.replace("0", &a.to_string());
            } else {
                result.push_str(&a.to_string());
            }
        }
        Actions::Multiply { a } => {
            let mut value = current.trim().parse::<u32>().unwrap_or(0);
            value *= *a as u32;
            result = value.to_string();
        }
        Actions::Divide { a } => {
            let mut value = current.trim().parse::<u32>().unwrap_or(0);
            value /= *a as u32;
            result = value.to_string();
        }
        Actions::Replace { a, b } => {
            result = current.replace(&a.to_string(), &b.to_string());
        }
        Actions::Oct => {
            let value = current.parse::<u32>().unwrap_or(0);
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
        return current.clone();
    }
    result
}

pub fn part_1() {
    // let mut results = Vec::new();
    // let permutations = permutations_up_to(&BUTTONS_PUSHED, 3);
    // for permutation in permutations.iter() {
    //     let mut result = String::from("0");
    //     for input in permutation {
    //         perform_button(&mut result, button_pressed(input))
    //     }
    //     results.push(result);
    // }
    // results.sort();
    // results.dedup();
    // let final_result: u32 = results.iter().map(|x| x.parse::<u32>().unwrap_or(0)).sum();
    // println!("Part 1: {final_result}");
}
pub fn part_2() {
    // let mut results = Vec::new();
    // let permutations = permutations_up_to(&BUTTONS_PUSHED, BUTTONS_PUSHED.len());
    // for permutation in permutations.iter() {
    //     let mut result = String::from("0");
    //     for input in permutation {
    //         perform_button(&mut result, button_pressed(input))
    //     }
    //     results.push(result);
    // }
    // results.sort();
    // results.dedup();
    // let final_result: u64 = results.iter().map(|x| x.parse::<u64>().unwrap_or(0)).sum();
    // println!("Part 2: {final_result}");
}
