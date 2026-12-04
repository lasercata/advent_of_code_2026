use std::fs;
use crate::common;

pub fn sol(filename: &str) -> usize {
    let file_content = fs::read_to_string(filename)
        .expect("Error while reading file")
        .replace("\n", "");

    let b = common::Barecode::new(&file_content);

    b.calc_min_instructions()
}
