use std::fs;
use crate::common;

// For a 3x3 (9 lights), the center is the only one having 4 connections.
// For any larger problem, just remove the 'outer shell' (all lights having strictly less than 4
// connections), and check for the n-1 problem.
// Can even remove the 'shell' for 3x3, and only the center will remain.

pub fn sol(filename: &str) -> u32 {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let mut g = common::GridGraph::from_str(&file_content)
        .unwrap_or_else(|e| panic!("Input malformed: {e}"));

    g.find_center()
}
