use std::fs;
// use std::io::{BufReader, BufRead};

use crate::common::{Map, Square};

#[cfg(test)]
mod tests;

/// Counts the number of squares in the given map
fn count_squares(map: &Map) -> u32 {
    let mut nb_squares: u32 = 0;

    for x in 0..map.size {
        for y in 0..map.size {
            for size in 1 .. (map.size - x.max(y)) {
                // println!("{}, {}, {}", x, y, size);

                if map.is_tree_at(x, y) {
                    let sq = Square::new(x, y, size);

                    // println!("sq: {:?}", sq);

                    if map.is_tree_square_at(&sq) {
                        nb_squares += 1;

                        // println!("Square found: {:?}", sq);
                    }
                }
            }
        }
    }

    nb_squares
}

pub fn sol(filename: &str) -> u32 {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let map = Map::new(&file_content);

    count_squares(&map)
}
