use std::fs;
// use std::io::{BufReader, BufRead};

use crate::common;

pub fn sol(filename: &str) -> String {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    // let file = fs::File::open(filename).expect("File opening error");
    // let reader = BufReader::new(file);
    // for line in reader.lines() {}

    let mut instructions = common::Instructions::new();
    instructions.from_str(&file_content);

    instructions
        .find_coords("SHOVEL")
        .expect("Some point was not found!")
        .to_string()
}
