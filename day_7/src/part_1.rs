use std::fs;
use std::collections::HashMap;

use crate::common::{Coord, Instr, InstrTarget, PointName};

/// Represents all the instructions
pub struct Instructions {
    i: HashMap<PointName, InstrTarget>,
}

impl Instructions {
    pub fn new() -> Self {
        Instructions { i: HashMap::new() }
    }

    /// Fills the hash map from the string instructions
    pub fn from_str(&mut self, input: &str) {
        for line in input.lines() {
            if let Some(i) = Instr::from_str(line) {
                let (pt, pos) = i.move_out();
                self.i.insert(pt, pos);
            }
            else {
                println!("Warning: error with input line: '{input}'");
            }
        }
    }

    /// Finds the coordinates of the requested point.
    /// Returns None if not found.
    pub fn find_coords(&self, pt_name: &str) -> Option<Coord> {
        let instr = self.i.get(pt_name)?;

        //TODO: to improve performance, it would be possible to make something to store calculated
        // points, so that no recursion is needed on the second time searching for them.
        // But the performance is acceptable like this (and it does not seems that points are reused
        // a lot).

        match instr {
            InstrTarget::At(pt) => Some(*pt),
            InstrTarget::Offset(offset, pt) => {
                let pt_coords = self.find_coords(pt)?;

                Some(pt_coords.from_offset(*offset))
            },
            InstrTarget::Between(pt1, pt2) => {
                let pt1_coords = self.find_coords(pt1)?;
                let pt2_coords = self.find_coords(pt2)?;

                Some(pt1_coords.mid_with(pt2_coords))
            },
        }
    }
}

pub fn sol(filename: &str) -> String {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let mut instructions = Instructions::new();
    instructions.from_str(&file_content);

    instructions
        .find_coords("SHOVEL")
        .expect("Some point was not found!")
        .to_string()
}
