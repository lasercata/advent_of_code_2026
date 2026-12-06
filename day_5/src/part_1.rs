use std::fs;

use crate::common;

//TODO: Struct to rpz instructions sequence (Vec<String> ?) (applied to a number)
// HashMap<u32, InstrSeq> to keep shortest instructions list to make a number
// And of course something to apply instructions to a number

pub fn sol(filename: &str) -> u32 {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let instr: common::InstrList = file_content.split_whitespace().collect();
    let m = common::Microwave::new(instr);
    // println!("{:?}", instr);

    m.get_sum_of_possible_numbers(Some(3))
}
