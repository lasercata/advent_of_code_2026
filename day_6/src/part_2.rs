use std::{fs, iter::once};
use std::collections::HashMap;

use crate::common::{self, Node};

// Define target IDs (e.g 1, 2, 3, [2026|7])
// 1. Find at which layer are the target numbers
// 2. BFS from first target number to find a corner (only two links)
// 3. BFS from that corner to find the Manhattan distance to the target numbers
// Now we have coordinates for the target numbers
// 4. Do operations to put 1, 2, 3 at their position

type Coord = (usize, usize);

/// Calculates the Manhattan distance between `a` and `b`.
fn manhattan_dist(a: Coord, b: Coord) -> usize {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

/// Represents the coordinates of the interesting nodes
#[derive(Debug)]
struct PartialMap {
    map: HashMap<Node, Coord>, // Coordinates of nodes
    c2: Node, // Reference node (corner 2)
    orig: (isize, isize), // Coordinates of the origin.
                 // Internally, all coords are indicated by taking 0, 0 as origin (on the corner).
    size: usize, // Size of the square grid
}

impl PartialMap {
    fn create(size: usize) -> Self {
        PartialMap { map: HashMap::new(), c2: 0, orig: (0, 0), size }
    }

    /// Sets the given corner as map origin.
    fn init_corner(&mut self, corner: Node) {
        self.map.insert(corner, (0, 0));
    }

    /// Sets the given corner as second point (coord `(size-1, 0)`)
    fn init_corner_2(&mut self, corner_2: Node) {
        self.map.insert(corner_2, (self.size - 1, 0));
        self.c2 = corner_2;
    }

    /// Adds the node `n`.
    /// Args:
    ///     - n: the node ID
    ///     - dist_to_corner_1: Manhattan distance between `n` and the corner 1 (origin)
    ///     - dist_to_corner_2: Manhattan distance between `n` and the corner 2 (size - 1, 0)
    ///     - layer: layer of `n`.
    fn add_node(
        &mut self,
        n: Node,
        dist_to_corner_1: usize,
        dist_to_corner_2: usize,
        layer: usize,
        // d_to_others: &HashMap<Node, usize>
    ) {
        let c0 = (dist_to_corner_1 - layer, layer);  // Does not takes size into account
        let c1 =
            if dist_to_corner_1 < self.size {
                c0
            }
            else {
                let diff: usize = 1 + dist_to_corner_1 - self.size;
                (c0.0 - diff, c0.1 + diff)
            };
        let c2 = (c1.1, c1.0);
        let corner_2 = self.map[&self.c2];

        if c1 != c2 && manhattan_dist(corner_2, c1) == manhattan_dist(corner_2, c2) {
            println!("Warning while adding node {n}: cannot ensure coordinates: 50% to be wrong");
            self.map.insert(n, c1);
        }
        else if manhattan_dist(corner_2, c1) == dist_to_corner_2 {
            self.map.insert(n, c1);
        }
        else {
            self.map.insert(n, c2);
        }
    }

    /// Mirrors the map along a 'vertical' axis
    fn mirror_x(&mut self) {
        for c in self.map.values_mut() {
            *c = ((self.size - 1) - c.0, c.1);
        }
    }

    /// Mirrors the map along the xy diagonal
    fn mirror_xy(&mut self) {
        for c in self.map.values_mut() {
            *c = (c.1, c.0);
        }
    }

    // /// Rotates the map by 90° counter-clockwise
    // fn rotate(&mut self) {
    //     self.mirror_xy();
    //     self.mirror_x();
    // }

    /// Returns the coordinates of `n` from the `self.orig`.
    fn get_coords_offseted(&self, n: Node) -> Option<Coord> {
        let c = self.map.get(&n)?;

        Some((
            c.0 + (self.orig.0 as isize) as usize,
            c.1 + (self.orig.1 as isize) as usize
        ))
    }

    /// Checks if the current situation matches the given anchor.
    /// If it does, it also internally sets the orig coords.
    fn match_anchor(&mut self, anchor: &HashMap<Node, Coord>) -> bool {
        let offsets: HashMap<Node, (isize, isize)> = anchor.iter().map(
            |(n, c)| (
                *n,
                (
                    (c.0 as isize) - (self.map[n].0 as isize),
                    (c.1 as isize) - (self.map[n].1 as isize),
                    )
            )
        ).collect();

        if offsets.len() == 0 {
            return false;
        }

        let (_, &first_o) = offsets.iter().next().unwrap();

        if offsets.iter().all(|(_, &o)| first_o == o) {
            self.orig = first_o;
            true
        }
        else {
            false
        }

        // anchor.iter().all(
        //     |(&n, &c)| self.get_coords_offseted(n).eq(&Some(c))
        // )
    }

    /// Try to twist the map till it works.
    /// There are only 8 possible ways to twist the map (4 rotations and their symmetries).
    /// Returns the coordinates of the target.
    fn adjust_map(&mut self, anchor: &HashMap<Node, Coord>, target: Node) -> Coord {
        let mut counter: usize = 0;

        while !self.match_anchor(anchor) {
            if counter % 2 == 0 {
                self.mirror_x();
            }
            else {
                self.mirror_xy();
            }

            // println!("{:?}", self.map);

            if counter >= 8 {
                panic!("\ninput error: cannot find corresponding coordinates.\nPlease rerun to maybe get the correct result (there is random selection in BFS due to hash maps)\n");
            }

            counter += 1;
        }

        self.get_coords_offseted(target).unwrap()
    }
}

/// Finds the coordinates requested for part2.
/// Args:
///     - g: the graph (already filled)
///     - anchor: the map giving the wanted coordinates for the selected points (usually 1, 2, 3)
///     - target_id: the node for which to find the coordinates.
///     - orig: the origin of the map. (only works for a given puzzle...)
fn find_coord(
    g: &mut common::GridGraph,
    anchor: HashMap<Node, Coord>,
    target_id: Node,
) -> Coord {
    // Calc dist to corners
    let corner_1 = g.find_corner_from(1, false);
    let corner_2 = g.find_corner_from(corner_1, true);
    let mut d_to_corner_1: HashMap<Node, usize> = HashMap::new();
    let mut d_to_corner_2: HashMap<Node, usize> = HashMap::new();

    for n in anchor.keys().chain(once(&target_id)) {
        d_to_corner_1.insert(*n, g.calc_distance(corner_1, *n));
        d_to_corner_2.insert(*n, g.calc_distance(corner_2, *n));
    }

    // println!("\nCorner 1: {}", corner_1);
    // println!("Corner 2: {}", corner_2);
    // println!("d_to_corner: {:?}", d_to_corner);

    // Calculate the grid size
    let size: usize = (g.count_nodes() as f64).sqrt() as usize;

    // Calculate layers
    let layers: HashMap<Node, usize> = g
        .peel()  // Note: this removes all nodes from graph.
        .into_iter()
        .filter(|(n, _)| d_to_corner_1.contains_key(n))
        .collect();

    // println!("layers: {:?}", layers);

    // Init the partial map
    // let mut pm = PartialMap::create((0, 0), size);
    let mut pm = PartialMap::create(size);
    pm.init_corner(corner_1);
    pm.init_corner_2(corner_2);
    // pm.init_n1(n1, d_to_corner[&n1], layers[&n1]);

    // for (n, d) in d_to_n1 {
    for &n in anchor.keys().chain(once(&target_id)) {
        pm.add_node(n, d_to_corner_1[&n], d_to_corner_2[&n], layers[&n]);
    }

    // println!("{:?}", pm);

    // Adjust the map
    pm.adjust_map(&anchor, target_id)
}

pub fn sol(
    filename: &str,
    anchor: HashMap<Node, Coord>,
    target_id: Node,
) -> String {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let mut g = common::GridGraph::from_str(&file_content)
        .unwrap_or_else(|e| panic!("Input malformed: {e}"));

    let coords = find_coord(&mut g, anchor, target_id);

    format!("{},{}", coords.0, coords.1)
}
