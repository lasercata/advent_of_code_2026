use std::fs;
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
    n1: Node, // Reference node
    orig: Coord, // Coordinates of the origin.
                 // Internally, all coords are indicated by taking 0, 0 as origin (on the corner).
    size: usize, // Size of the square grid
}

impl PartialMap {
    fn create(orig: Coord, size: usize) -> Self {
        PartialMap { map: HashMap::new(), n1: 0, orig, size }
    }

    /// Sets the given corner as map origin.
    fn init_corner(&mut self, corner: Node) {
        self.map.insert(corner, (0, 0));
    }

    /// Sets the 'n1' node (reference node from anchor).
    /// Args:
    ///     - n1: the node ID
    ///     - dist_to_corner: Manhattan distance between `n1` and the corner
    ///     - layer: layer of `n1`.
    fn init_n1(&mut self, n1: Node, dist_to_corner: usize, layer: usize) {
        let coords = if dist_to_corner < self.size {
            (dist_to_corner - layer, layer)
        }
        else {
            let diff: usize = 1 + dist_to_corner - self.size;
            (dist_to_corner - layer - diff, layer + diff)
        };

        self.map.insert(n1, coords);
        self.n1 = n1;
    }

    /// Adds the node `n`.
    /// Args:
    ///     - n: the node ID
    ///     - dist_to_corner: Manhattan distance between `n` and the corner
    ///     - dist_to_n1: Manhattan distance between `n` and `n1`
    ///     - layer: layer of `n`.
    fn add_node(
        &mut self,
        n: Node,
        dist_to_corner: usize,
        dist_to_n1: usize,
        layer: usize,
        // d_to_others: &HashMap<Node, usize>
    ) {
        let c0 = (dist_to_corner - layer, layer);  // Does not takes size into account
        let c1 =
            if dist_to_corner < self.size {
                c0
            }
            else {
                let diff: usize = 1 + dist_to_corner - self.size;
                (c0.0 - diff, c0.1 + diff)
            };
        let c2 = (c1.1, c1.0);
        let c_n1 = self.map[&self.n1];

        // if d_to_others.iter().all(|(nd, &d)| {
        //     if let Some(c_ref) = self.map.get(nd) {
        //         manhattan_dist(*c_ref, c1) == d
        //         // manhattan_dist(*c_ref, c1) == d || manhattan_dist(*c_ref, c2) == d
        //     }
        //     else {
        //         println!("While testing adding node {n}, node {nd} not yet here");
        //         true
        //     }
        // }) {
        //     println!("azerazerazerazerazerazerazer ({n})");
        // }

        if c1 != c2 && manhattan_dist(c_n1, c1) == manhattan_dist(c_n1, c2) {
            println!("Warning while adding node {n}: cannot ensure coordinates: 50% to be wrong");
            self.map.insert(n, c1);
        }
        else if manhattan_dist(c_n1, c1) == dist_to_n1 {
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

        Some((c.0 + self.orig.0, c.1 + self.orig.1))
    }

    /// Checks if the current situation matches the given anchor
    fn match_anchor(&self, anchor: &HashMap<Node, Coord>) -> bool {
        anchor.iter().all(
            |(&n, &c)| self.get_coords_offseted(n).eq(&Some(c))
        )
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
    orig: Coord
) -> Coord {
    // Calc dist to corner
    let corner = g.find_corner_from(1);
    let mut d_to_corner: HashMap<Node, usize> = HashMap::new();

    for n in anchor.keys() {
        d_to_corner.insert(*n, g.calc_distance(corner, *n));
    }
    d_to_corner.insert(target_id, g.calc_distance(corner, target_id));

    // println!("\nCorner: {}", corner);
    // println!("d_to_corner: {:?}", d_to_corner);

    // Distance to 1 (or first node from anchor)
    let mut d_to_n1: HashMap<Node, usize> = HashMap::new();
    let (&n1, _) = anchor.iter().next().expect("error: `anchor` must have at least one element");

    for n in anchor.keys() {
        if n != &n1 {
            d_to_n1.insert(*n, g.calc_distance(n1, *n));
        }
    }
    d_to_n1.insert(target_id, g.calc_distance(n1, target_id));

    // println!("n1: {}", n1);
    // println!("d_to_n1: {:?}", d_to_n1);

    // // TESTSETSETSET
    // // {i: {j1: d(i, j1), ...}, ...}
    // let mut d_test: HashMap<Node, HashMap<Node, usize>> = HashMap::new();
    // for i in vec![1, 2, 3, target_id] { //TODO: anchor.keys()...
    //     let mut inner: HashMap<Node, usize> = HashMap::new();
    //
    //     for j in vec![1, 2, 3, target_id] {
    //         if i != j {
    //             inner.insert(j, g.calc_distance(i, j));
    //         }
    //     }
    //
    //     d_test.insert(i, inner);
    // }

    // println!("{:?}", d_test);

    // Calculate the grid size
    let size: usize = (g.count_nodes() as f64).sqrt() as usize;

    // Calculate layers
    let layers: HashMap<Node, usize> = g
        .peel()  // Note: this removes all nodes from graph.
        .into_iter()
        .filter(|(n, _)| d_to_corner.contains_key(n))
        .collect();

    // println!("layers: {:?}", layers);

    // Init the partial map
    // let mut pm = PartialMap::create((0, 0), size);
    let mut pm = PartialMap::create(orig, size);
    pm.init_corner(corner);
    pm.init_n1(n1, d_to_corner[&n1], layers[&n1]);

    for (n, d) in d_to_n1 {
        // pm.add_node(n, d_to_corner[&n], d, layers[&n], &d_test[&n]);
        pm.add_node(n, d_to_corner[&n], d, layers[&n]);
    }

    // println!("{:?}", pm);

    // Adjust the map
    pm.adjust_map(&anchor, target_id)
}

pub fn sol(
    filename: &str,
    anchor: HashMap<Node, Coord>,
    target_id: Node,
    orig: Coord,
) -> String {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let mut g = common::GridGraph::from_str(&file_content)
        .unwrap_or_else(|e| panic!("Input malformed: {e}"));

    let coords = find_coord(&mut g, anchor, target_id, orig);

    format!("{},{}", coords.0, coords.1)
}
