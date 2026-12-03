
/// Representation of a map of size x size (linearized internally)
pub struct Map {
    pub size: usize,
    map: Vec<char>,
}

impl Map {
    /// Creates a new map from a string representation
    pub fn new(map_rpz: &str) -> Self {
        // Remove whitespace
        let map_rpz = map_rpz.trim();

        // Init Self
        let size: usize = map_rpz.lines().count();
        let mut map: Vec<char> = Vec::new();

        for line in map_rpz.lines() {
            // Check size is square
            if line.chars().count() != size {
                panic!("Map creation: invalid line size (found something different of {})", size);
            }

            for c in line.chars() {
                map.push(c);
            }
        }

        Map {
            size,
            map,
        }
    }

    /// Returns the char at line `x` and column `y`.
    fn get(&self, x: usize, y: usize) -> Option<&char> {
        self.map.get(x * self.size + y)
    }

    /// Checks if point at `(x, y)` (line `x`, col `y`) is a tree
    pub fn is_tree_at(&self, x: usize, y: usize) -> bool {
        match self.get(x, y) {
            None => false,
            Some(c) => *c == '#',
        }
    }

    /// Checks if the given square corresponds to a tree square
    pub fn is_tree_square_at(&self, sq: &Square) -> bool {
        self.is_tree_at(sq.x, sq.y) &&
            self.is_tree_at(sq.x + sq.size, sq.y) &&
            self.is_tree_at(sq.x, sq.y + sq.size) &&
            self.is_tree_at(sq.x + sq.size, sq.y + sq.size)
    }
}

/// Represents a square (by its top-left corner and size)
#[derive(Debug)]
pub struct Square {
    x: usize,
    y: usize,
    size: usize,
}

impl Square {
    pub fn new(x: usize, y: usize, size: usize) -> Self {
        Square {x, y, size}
    }
}
