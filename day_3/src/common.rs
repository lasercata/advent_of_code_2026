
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
        if x >= self.size || y >= self.size {
            None
        }
        else {
            self.map.get(x * self.size + y)
        }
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

    /// Checks if the given square corresponds to one, or multiple tree square, modulo a (or
    /// multiple) rotation (part 2)
    pub fn is_tree_rot_square_at(&self, sq: &Square) -> u32 {
        // Define the base coord of a non rotated square:
        // a b
        // c d
        let a = (sq.x, sq.y);
        let b = (sq.x, sq.y + sq.size);
        let c = (sq.x + sq.size, sq.y);
        let d = (sq.x + sq.size, sq.y + sq.size);

        let mut nb_valid_squares: u32 = 0;

        // Test for all rotations (clockwise from 0° (no rotation) to nearly 90°)
        // This still allow to have a unique representation for a square
        for rot in 0 .. sq.size {
            // Avoid negative indexes
            if sq.x + sq.size < rot || sq.y < rot || sq.y + sq.size < rot {
                continue;
            }

            if self.is_tree_at(a.0, a.1) &&
                self.is_tree_at(b.0 + rot, b.1 - rot) &&
                self.is_tree_at(c.0 - rot, c.1 - rot) &&
                self.is_tree_at(d.0, d.1 - (2*rot))
            {
                nb_valid_squares += 1;

                // println!(
                //     "rot: {};  a: ({}, {})  b: ({}, {})  c: ({}, {})  d: ({}, {})",
                //     rot,
                //     a.0, a.1,
                //     b.0 + rot, b.1 - rot,
                //     c.0 - rot, c.1 - rot,
                //     d.0, d.1 - (2*rot)
                // );
            }
        };

        nb_valid_squares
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
