use std::sync::LazyLock;

use crate::utils;

const INPUT: &str = "input/day_05.txt";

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

static BUTTONS_PUSHED: LazyLock<Vec<String>> = LazyLock::new(|| {
    utils::read_input_to_string(INPUT)
        .trim()
        .split(' ')
        .map(str::to_owned)
        .collect()
});

fn permutations_up_to<T: Clone>(items: &[T], max_len: usize) -> Vec<Vec<T>> {
    fn recurse<T: Clone>(
        items: &[T],
        max_len: usize,
        current: &mut Vec<T>,
        result: &mut Vec<Vec<T>>,
    ) {
        result.push(current.clone());

        if current.len() == max_len {
            return;
        }

        for item in items {
            current.push(item.clone());
            recurse(items, max_len, current, result);
            current.pop();
        }
    }

    let mut result = Vec::new();
    recurse(items, max_len, &mut Vec::new(), &mut result);
    result
}

fn is_button(input: &str) -> bool {
    input.starts_with('[') && input.ends_with(']')
}

fn button_pressed(input: &str) -> Actions {
    if !is_button(input) {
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

fn perform_button(result: &mut String, action: Actions) {
    match action {
        Actions::Append { a } => {
            if result == "0" {
                *result = result.replace("0", &a.to_string());
            } else {
                result.push_str(&a.to_string());
            }
        }
        Actions::Multiply { a } => {
            let mut value = result.trim().parse::<u32>().unwrap_or(0);
            value *= a as u32;
            *result = value.to_string();
        }
        Actions::Divide { a } => {
            let mut value = result.trim().parse::<u32>().unwrap_or(0);
            value /= a as u32;
            *result = value.to_string();
        }
        Actions::Replace { a, b } => {
            *result = result.replace(&a.to_string(), &b.to_string());
        }
        Actions::Oct => {
            let value = result.parse::<u32>().unwrap_or(0);
            *result = format!("{:o}", value);
        }
        Actions::Backspace => {
            result.pop();
        }
        Actions::None => {}
    }
}

pub fn part_1() {
    let mut results = Vec::new();
    let permutations = permutations_up_to(&BUTTONS_PUSHED, 3);
    for permutation in permutations.iter() {
        let mut result = String::from("0");
        for input in permutation {
            perform_button(&mut result, button_pressed(input))
        }
        results.push(result);
    }
    results.sort();
    results.dedup();
    let final_result: u32 = results.iter().map(|x| x.parse::<u32>().unwrap_or(0)).sum();
    println!("Part 1: {final_result}");
}
pub fn part_2() {}
