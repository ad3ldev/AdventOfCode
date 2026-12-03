use std::fs;

pub fn read_input_to_string(input: &str) -> String {
    fs::read_to_string(input).expect("No file found")
}
