use std::collections::HashMap;

/// A directed graph that can list the outgoing edges of a node.
pub trait Graph {
    /// Returns the nodes `node` has edges to, in order. Unknown nodes have none.
    fn neighbors(&self, node: u32) -> &[u32];
}

impl Graph for HashMap<u32, Vec<u32>> {
    fn neighbors(&self, node: u32) -> &[u32] {
        self.get(&node).map(Vec::as_slice).unwrap_or_default()
    }
}

/// Returns every node reachable from `start`, in breadth-first order.
pub fn bfs(_graph: &impl Graph, start: u32) -> Vec<u32> {
    todo!("breadth-first search starting at node {start}")
}

/// Runs a breadth-first search for every query on at most `num_workers`
/// threads and returns the visit order for each start node.
pub fn concurrent_bfs_queries(
    _graph: &(impl Graph + Sync),
    queries: &[u32],
    num_workers: usize,
) -> HashMap<u32, Vec<u32>> {
    todo!("run {} queries on {num_workers} workers", queries.len())
}
