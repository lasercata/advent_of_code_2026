use std::fs;
use crate::common;

pub fn sol(filename: &str) -> usize {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    common::run_prog(&file_content)
}
