use std::fs::File;
use std::io::{BufReader, BufRead};

use crate::common;

// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
// r, o, y, g, b, v
// Joker: ?

// min instructions >= number of different letters
// Sliding window of increasing size (starting from the number of different letters)
// Check that there is no conflict, and assign letters to ?.

pub fn sol(filename: &str) -> usize {
    let file = File::open(filename).expect("File opening error");
    let reader = BufReader::new(file);

    let mut total_instructions = 0;

    for line in reader.lines() {
        let l = line.expect("Error while getting a line");
        let b = common::Barecode::new(&l);

        total_instructions += b.calc_min_instructions();
    }

    total_instructions
}
