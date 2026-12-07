use std::collections::{HashMap, HashSet, VecDeque};

pub type Node = u32;
type NodeList = HashSet<Node>;

/// Represents a non-directed graph (with an adjacency list)
pub struct GridGraph {
    g: HashMap<Node, NodeList>,
}

impl GridGraph {
    pub fn new() -> Self {
        GridGraph { g: HashMap::new() }
    }

    pub fn clone(&self) -> Self {
        GridGraph { g: self.g.clone() }
    }

    /// Adds the link `n1` <-> `n2` in the graph
    fn add_connection(&mut self, n1: Node, n2: Node) {
        let c1 = self.g.entry(n1).or_insert_with(HashSet::new);
        c1.insert(n2);

        let c2 = self.g.entry(n2).or_insert_with(HashSet::new);
        c2.insert(n1);
    }

    /// Parses the input string
    pub fn from_str(input: &str) -> Result<Self, String> {
        let mut g = GridGraph::new();

        for line in input.trim().split_whitespace() {
            let (id_str, li) = line
                .split_once('-')
                .ok_or_else(|| format!("malformed line: '{line}'"))?;

            let id: Node = id_str
                .parse()
                .map_err(|e| format!("error with line '{line}' while parsing ID: {e}"))?;

            for id_c_str in li.split(',') {
                let id_c: Node = id_c_str
                    .parse()
                    .map_err(|e| format!("error with line '{line}' while parsing ID: {e}"))?;

                g.add_connection(id, id_c);
            }
        };

        Ok(g)
    }

    /// Counts the number of nodes contained in the graph
    pub fn count_nodes(&self) -> usize {
        self.g.len()
    }

    /// Counts the number of connections the node `n` has.
    fn count_connections(&self, n: Node) -> Option<usize> {
        Some(self.g.get(&n)?.len())
    }

    /// Removes the node `n` from the graph.
    /// Returns the list of nodes that were connected to `n`.
    fn remove_node(&mut self, n: Node) -> Option<NodeList> {
        // Remove node
        let c_lst = self.g.remove(&n)?;

        // Remove connections
        for nc in &c_lst {
            if let Some(v) = self.g.get_mut(&nc) {
                v.remove(nc);
            }
        }

        Some(c_lst)
    }

    /// Removes all nodes given `n_lst` from the graph.
    /// Returns the list of nodes that were connected to a removed node (without removed nodes).
    fn remove_nodes(&mut self, n_lst: NodeList) -> NodeList {
        let mut ret: NodeList = HashSet::new();

        for n in &n_lst {
            if let Some(nodes) = self.remove_node(*n) {
                ret.extend(nodes);
            }
        }

        // Remove removed nodes from return value
        ret.retain(|n| !n_lst.contains(&n) && self.g.contains_key(&n));

        ret
    }

    /// Find all nodes having stricly less than 4 connections (corresponding to the 'outer layer').
    fn get_outer_layer(&self) -> NodeList {
        let first_outer: HashMap<&Node, &NodeList> = self.g
            .iter()
            .filter(|(n, _)| self.count_connections(**n).unwrap_or(10) < 4)
            .collect();

        first_outer.keys().copied().copied().collect()
    }

    // /// Finds the node at the center of the grid graph, by removing all layers.
    // /// This removes all nodes from the graph apart the center one.
    // pub fn find_center_old(&mut self) -> Node {
    //     // Base case
    //     if self.count_nodes() == 1 {
    //         // Unwrap is safe because we know there is exactly one element.
    //         let (n, _) = self.g.iter().next().unwrap();
    //         return *n;
    //     }
    //
    //     // Find the first outer layer
    //     let mut to_del = self.get_outer_layer();
    //
    //     // Remove all layers, one by one
    //     while self.count_nodes() > 1 {
    //         to_del = self.remove_nodes(to_del);
    //     }
    //
    //     // Return the last standing node
    //     let (n, _) = self.g.iter().next().unwrap();
    //     *n
    // }

    /// Finds the node at the center of the grid graph, by removing all layers.
    /// This removes all nodes from the graph.
    pub fn find_center(&mut self) -> Node {
        let layers = self.peel();
        *layers.iter().max_by_key(|e| e.1).unwrap().0
    }

    /// Calculates the layers of every node in the graph.
    /// This removes all nodes from the graph.
    /// Returns a map of `{node: layer_#}` (where `layer_#` is the number of the layer, 0 being the
    /// outermost one).
    pub fn peel(&mut self) -> HashMap<Node, usize> {
        let mut layers: HashMap<Node, usize> = HashMap::new();
        let mut layer: usize = 0;

        // Find the first outer layer
        let mut to_del = self.get_outer_layer();

        // Remove all layers, one by one
        while self.count_nodes() > 0 {
            layers.extend(to_del.iter().map(|n| (*n, layer)).collect::<HashMap<Node, usize>>());
            layer += 1;

            to_del = self.remove_nodes(to_del);
        }

        layers
    }

    /// Runs BFS from `start`.
    /// Calls `f` on every node, with the node and its distance from start as arguments.
    /// Stops when `f` returns `true`.
    /// Args:
    ///     - start: the node on which start the BFS
    ///     - test_start: if `true`, run `f` on `start` (and can stop here). Otherwise, skip the
    ///     test for the first node (useful to find another corner for example)
    ///     - f: the function indicating when to stop, and giving node and distance to start to
    ///     caller.
    fn bfs<F>(&self, start: Node, test_start: bool, mut f: F)
    where
        F: FnMut(Node, usize) -> bool
    {
        let mut queue: VecDeque<(Node, usize)> = VecDeque::new();
        let mut seen: HashSet<Node> = HashSet::new();
        queue.push_back((start, 0));
        seen.insert(start);

        // Apply f for the start node
        if test_start && f(start, 0) {
            return;
        }

        while let Some((node, dist)) = queue.pop_front() {
            if let Some(neighbors) = self.g.get(&node) {
                for neighbor in neighbors {
                    if !seen.contains(neighbor) {
                        seen.insert(*neighbor);

                        if f(*neighbor, dist + 1) {
                            return;
                        }

                        queue.push_back((*neighbor, dist + 1));
                    }
                }
            }
        }
    }

    /// Finds the closest corner from `node` (using BFS).
    /// Args:
    ///     - node: the start node
    ///     - impose_different: if `false` and `node` is a corner, return `node`. Otherwise, will
    ///     search for the closest corner that is not `node`.
    pub fn find_corner_from(&self, node: Node, impose_different: bool) -> Node {
        let mut corner: Option<Node> = None;

        self.bfs(
            node,
            !impose_different,
            |n, _| {
                if self.count_connections(n).unwrap_or(0) == 2 {
                    corner = Some(n);
                    true
                }
                else {false}
            }
        );

        corner.unwrap()
    }

    /// Calculates the Manhattan distance between `a` and `b` (using BFS).
    pub fn calc_distance(&self, a: Node, b: Node) -> usize {
        let mut dist: Option<usize> = None;

        self.bfs(
            a,
            true,
            |n, d| {
                if n == b {
                    dist = Some(d);
                    true
                }
                else {
                    false
                }
            }
        );

        dist.unwrap()
    }
}
