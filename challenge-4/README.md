[View the Scoreboard](SCOREBOARD.md)

# Challenge 4: Concurrent Graph BFS Queries

## Problem Statement

You have one graph and many breadth-first search (BFS) queries against it. Each query is a start node, and its answer is the order in which BFS visits the nodes reachable from that node. Run the queries in parallel on a fixed number of worker threads.

The graph sits behind a small trait, so the same code works with the `HashMap` adjacency list that's provided or any other representation. That also lets the tests hand you a graph that watches how you use it.

## Function Signatures

```rust
pub trait Graph {
    fn neighbors(&self, node: u32) -> &[u32];
}

impl Graph for HashMap<u32, Vec<u32>> { /* provided */ }

pub fn bfs(graph: &impl Graph, start: u32) -> Vec<u32>

pub fn concurrent_bfs_queries(
    graph: &(impl Graph + Sync),
    queries: &[u32],
    num_workers: usize,
) -> HashMap<u32, Vec<u32>>
```

## Requirements

1. `bfs` visits `start` first, then everything reachable from it in breadth-first order. For each node, follow its edges in the order `neighbors` returns them. Every node appears once, even with cycles and self-loops. A node that isn't in the graph has no edges, so `bfs` returns just `[start]`.
2. `concurrent_bfs_queries` returns a map from each start node to its `bfs` order. A start node that appears more than once in `queries` appears once in the map.
3. With more than one worker, searches must really run at the same time, and at most `num_workers` threads may search the graph.
4. With `num_workers == 0` or no queries, return an empty map.

The tests check rule 3 directly. One of them passes in a graph that notices whether two searches are inside it at the same time, and which threads called it.

## Example

```rust
let graph: HashMap<u32, Vec<u32>> = HashMap::from([
    (0, vec![1, 2]),
    (1, vec![2, 3]),
    (2, vec![3]),
    (3, vec![4]),
    (4, vec![]),
]);

let results = concurrent_bfs_queries(&graph, &[0, 1, 2], 2);
// results[&0] == [0, 1, 2, 3, 4]
// results[&1] == [1, 2, 3, 4]
// results[&2] == [2, 3, 4]
```

## Constraints

- Up to 10,000 nodes and a few hundred queries.
- `num_workers` can be larger than the number of queries.
- Standard library only.

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 4` from the repository root. It copies the starter code to `challenge-4/submissions/<your-username>/solution.rs`.
- **Implement** `bfs` and `concurrent_bfs_queries`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-4/submissions/<your-username>
cargo test
```

Or from the `challenge-4/` directory:

```bash
./run_tests.sh <your-username>
```
