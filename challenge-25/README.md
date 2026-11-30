[View the Scoreboard](SCOREBOARD.md)

# Challenge 25: Graph Algorithms: Shortest Paths

## Problem Statement

Find the shortest paths from one vertex to every other vertex of a directed graph, three ways. Each algorithm handles a more general kind of graph than the one before, and costs more:

1. `breadth_first_search`: every edge counts as 1. Visit vertices in order of distance, using a queue. O(V + E).
2. `dijkstra`: edges have weights that can't be negative. Always continue from the closest vertex you haven't finished yet, using a priority queue. O((V + E) log V).
3. `bellman_ford`: weights can be negative. Relax every edge V - 1 times. If some path can still get shorter after that, a negative cycle is involved, and the vertices it leads to have no shortest path at all. O(V × E).

## Types and Function Signatures

```rust
pub struct ShortestPaths<D> {
    pub distance: Vec<D>,
    pub previous: Vec<Option<usize>>,
}

pub enum Distance {
    Finite(i64),
    Unreachable,
    NegativeInfinity,
}

pub fn breadth_first_search(graph: &[Vec<usize>], source: usize) -> ShortestPaths<Option<usize>>
pub fn dijkstra(graph: &[Vec<(usize, u64)>], source: usize) -> ShortestPaths<Option<u64>>
pub fn bellman_ford(graph: &[Vec<(usize, i64)>], source: usize) -> ShortestPaths<Distance>
```

## Input Format

- A graph is an adjacency list. Vertices are numbered `0..graph.len()`, and `graph[u]` lists the edges leaving `u`: for `breadth_first_search` just the vertex each edge leads to, for the other two `(vertex, weight)` pairs.
- Edges are one-way. There can be several edges between the same two vertices, and edges from a vertex to itself.
- `dijkstra` takes `u64` weights, so a negative weight can't even be passed in. `bellman_ford` takes `i64`.
- `source` and every edge's target are valid vertices, and path lengths fit comfortably in the integer types, so you don't need checked arithmetic.

## Output Format

`ShortestPaths` holds two vectors with one entry per vertex:

- `distance[v]`: the length of a shortest path from `source` to `v`. That's a number of edges for `breadth_first_search` and a total weight for the others, with `None` (or `Distance::Unreachable`) when no path reaches `v`. The source's distance is 0.
- `previous[v]`: the vertex just before `v` on a shortest path, so following `previous` back from any vertex rebuilds its path. It's `None` for the source and for every vertex without a shortest path.

When several shortest paths lead to a vertex, any of them is fine. The tests check that every `previous` entry belongs to a shortest path rather than expecting a particular one.

`bellman_ford` reports `Distance::NegativeInfinity` for every vertex that a path from the source can reach through a negative cycle, a cycle whose weights add up to less than zero. Going around the cycle once more always makes such a path shorter, so there's no shortest one. That includes the vertices after the cycle, and the source itself if it's on one. A negative cycle that the source can't reach doesn't change anything.

## Requirements

1. `breadth_first_search` runs in O(V + E). One of the tests gives it a vertex with a million neighbors.
2. `dijkstra` runs in O((V + E) log V) with `std::collections::BinaryHeap`. The tests give it 200,000 vertices, 600,000 edges and 5 seconds, which a version that scans every vertex to find the closest one (O(V²)) won't make.
3. `bellman_ford` runs in O(V × E).

## Sample Input and Output

### Sample Input 1

```
breadth_first_search(&[vec![1, 2], vec![0, 3, 4], vec![0, 5], vec![1], vec![1], vec![2]], 0)
```

### Sample Output 1

```
ShortestPaths {
    distance: [Some(0), Some(1), Some(1), Some(2), Some(2), Some(2)],
    previous: [None, Some(0), Some(0), Some(1), Some(1), Some(2)],
}
```

### Sample Input 2

```
dijkstra(
    &[
        vec![(1, 5), (2, 10)],
        vec![(0, 5), (3, 3), (4, 2)],
        vec![(0, 10), (5, 2)],
        vec![(1, 3)],
        vec![(1, 2)],
        vec![(2, 2)],
    ],
    0,
)
```

### Sample Output 2

```
ShortestPaths {
    distance: [Some(0), Some(5), Some(10), Some(8), Some(7), Some(12)],
    previous: [None, Some(0), Some(0), Some(1), Some(1), Some(2)],
}
```

### Sample Input 3

```
bellman_ford(
    &[
        vec![(1, 6), (2, 7)],
        vec![(3, 5)],
        vec![(1, -2), (3, 4)],
        vec![(4, 2)],
        vec![],
    ],
    0,
)
```

### Sample Output 3

```
ShortestPaths {
    distance: [Finite(0), Finite(5), Finite(7), Finite(10), Finite(12)],
    previous: [None, Some(2), Some(0), Some(1), Some(3)],
}
```

Going through 2 reaches 1 for 7 - 2 = 5, less than the direct edge's 6.

### Sample Input 4

```
bellman_ford(&[vec![(1, 2)], vec![(2, 2)], vec![(3, 2)], vec![(1, -7)]], 0)
```

### Sample Output 4

```
ShortestPaths {
    distance: [Finite(0), NegativeInfinity, NegativeInfinity, NegativeInfinity],
    previous: [None, None, None, None],
}
```

The cycle 1 -> 2 -> 3 -> 1 adds up to 2 + 2 - 7 = -3.

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 25` from the repository root. It copies the starter code to `challenge-25/submissions/<your-username>/solution.rs`.
- **Implement** the three functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-25/submissions/<your-username>
cargo test
```

Or from the `challenge-25/` directory:

```bash
./run_tests.sh <your-username>
```
