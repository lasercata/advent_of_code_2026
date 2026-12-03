use std::fs;
use std::cmp::Ordering;
use crate::common::{self, PROG_CHARS};

/// Reorganizes the program to maximize distance
fn reorganize_prog(prog: &str) -> String {
    let mut chars: Vec<char> = prog.chars().collect();

    chars.sort_by(
        |a, b| {
            let pa = PROG_CHARS.find(*a).expect("Invalid program input");
            let pb = PROG_CHARS.find(*b).expect("Invalid program input");

            if pa == 0 {  // This is to sort the 'r' first (order is 054321)
                Ordering::Less
            }
            else if pb == 0 {
                Ordering::Greater
            }
            else {
                pb.cmp(&pa)
            }
        }
    );

    // println!("{:?}", chars);

    chars.into_iter().collect()
}

pub fn sol(filename: &str) -> usize {
    let file_content = fs::read_to_string(filename).expect("File reading error").replace("\n", "");

    // The best way to reorganize the program is always to sort it in order 054321 (put all 'r',
    // then all 'v', 'b', 'g', 'y', and 'o').
    let new_prog = reorganize_prog(&file_content);

    common::run_prog(&new_prog)
}
