use std::fs;

use crate::common;

pub fn sol(filename: &str) -> u32 {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let instr: common::InstrList = file_content.split_whitespace().collect();
    let m = common::Microwave::new(instr);

    m.get_sum_of_possible_numbers(None)
}
