use std::collections::HashMap;
use std::fs;
use std::io::{BufReader, BufRead};

struct Counter {
    map: HashMap<u16, usize>,
}

impl Counter {
    fn new() -> Self {
        Counter {
            map: HashMap::new()
        }
    }

    /// Increments count for `nb` (or add it).
    fn add_nb(&mut self, nb: u16) {
        *self.map.entry(nb).or_insert(0) += 1;
    }

    /// Finds the key that has the maximum associated value
    fn find_max(&self) -> Option<u16> {
        let mut max_val: usize = 0;
        let mut max_key: Option<u16> = None;

        for (key, val) in &self.map {
            if *val > max_val {
                max_val = *val;
                max_key = Some(*key);
            }
        }

        max_key
    }

    /// Returns the `n`th most common things, i.e the keys having the highest
    /// values. Those elements are removed from the hash map.
    fn get_most_common(&mut self, n: usize) -> Vec<u16> {
        let mut most_common_keys: Vec<u16> = Vec::new();

        for _ in 0..n {
            let Some(max_key) = self.find_max() else {
                break;
            };

            most_common_keys.push(max_key);

            self.map.remove(&max_key);
        }

        most_common_keys
    }

    /// Problem solution (product of the `n`th most common keys)
    fn get_sol(&mut self, n: usize) -> u32 {
        let most_common_keys = self.get_most_common(n);

        most_common_keys.iter().fold(1, |acc, &x| acc * (x as u32))
    }
}

pub fn sol(filename: &str) -> u32 {
    // let file_content = fs::read_to_string(filename).expect("File reading error");

    let file = fs::File::open(filename).expect("File opening error");
    let reader = BufReader::new(file);

    let mut counter = Counter::new();

    for line_res in reader.lines() {
        let Ok(line) = line_res else {
            println!("Error reading a line (skipping to next one)");
            continue;
        };

        let nb: u16 = line.parse().expect("Error while converting str to int");

        counter.add_nb(nb);
    }

    counter.get_sol(3)
}
