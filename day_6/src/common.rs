use std::collections::{HashMap, HashSet};

type Node = u32;
type NodeList = HashSet<Node>;

/// Represents a non-directed graph (with an adjacency list)
pub struct GridGraph {
    g: HashMap<Node, NodeList>,
}

impl GridGraph {
    pub fn new() -> Self {
        GridGraph { g: HashMap::new() }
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
    fn count_nodes(&self) -> usize {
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
        ret.retain(|n| !n_lst.contains(&n));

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

    /// Finds the node at the center of the grid graph.
    pub fn find_center(&mut self) -> Node {
        // Base case
        if self.count_nodes() == 1 {
            // Unwrap is safe because we know there is exactly one element.
            let (n, _) = self.g.iter().next().unwrap();
            return *n;
        }

        // Find the first outer layer
        let mut to_del = self.get_outer_layer();

        // Remove all layers, one by one
        while self.count_nodes() > 1 {
            to_del = self.remove_nodes(to_del);
        }

        // Return the last standing node
        let (n, _) = self.g.iter().next().unwrap();
        *n
    }
}
