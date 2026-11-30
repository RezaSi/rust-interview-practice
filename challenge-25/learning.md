# Learning Materials for Graph Algorithms: Shortest Paths

## Graphs as Vectors of Indexes

The usual way to store a graph is an adjacency list: one list of outgoing edges per vertex. In Rust that's `Vec<Vec<usize>>`, or `Vec<Vec<(usize, u64)>>` with weights. Vertices are plain indexes.

That choice matters more in Rust than in most languages. A graph built from nodes that point to each other has cycles of references, and the borrow checker won't let you write that with plain references; you'd need `Rc<RefCell<Node>>` and weak pointers. Indexes into a `Vec` sidestep all of it: any vertex can refer to any other, and there's one owner, the `Vec`. The same "indexes as handles" pattern shows up in arenas, ECS game engines and compilers.

Keeping each edge's target and weight together as a tuple also means they can't get out of step, which can happen with two parallel lists like `graph[u][i]` and `weights[u][i]`.

## Breadth-First Search

Breadth-first search visits vertices in order of their distance from the source: first the source, then everything one edge away, then two, and so on. A queue keeps that order: vertices discovered while processing distance `d` go to the back and come out only after every vertex at distance `d`.

```rust
let mut queue = VecDeque::from([source]);
while let Some(u) = queue.pop_front() {
    for &v in &graph[u] {
        if distance[v].is_none() {
            distance[v] = distance[u].map(|d| d + 1);
            previous[v] = Some(u);
            queue.push_back(v);
        }
    }
}
```

Every vertex is queued at most once and every edge looked at once: O(V + E).

## Dijkstra's Algorithm

Dijkstra generalizes the queue to weighted edges: instead of "first in, first out", always continue from the unfinished vertex with the smallest known distance. With no negative edges, that vertex's distance can't improve any more, because every other path to it goes through vertices that are already at least as far away.

`std::collections::BinaryHeap` is a max-heap, so entries are wrapped in `Reverse` to make the smallest come out first. Tuples compare field by field, so `Reverse((distance, vertex))` orders by distance:

```rust
let mut heap = BinaryHeap::from([Reverse((0, source))]);
while let Some(Reverse((d, u))) = heap.pop() {
    if distance[u] != Some(d) {
        continue; // stale: u was reached more cheaply after this entry was pushed
    }
    for &(v, weight) in &graph[u] {
        let candidate = d + weight;
        if distance[v].is_none_or(|current| candidate < current) {
            distance[v] = Some(candidate);
            previous[v] = Some(u);
            heap.push(Reverse((candidate, v)));
        }
    }
}
```

Textbook Dijkstra lowers a vertex's priority in place ("decrease-key"). `BinaryHeap` can't do that, so the code pushes a new entry and skips stale ones when they come off the heap. That's called lazy deletion. The heap can hold up to E entries, which still gives O((V + E) log V).

### Why Weights Can't Be Negative

With a negative edge, a vertex that has already come off the heap can still be reached more cheaply later, through the negative edge. A version that never revisits finished vertices then returns wrong distances; a version that lets them be revisited stays correct but can take exponential time on some graphs. Here `dijkstra` takes `u64` weights, so the compiler rejects negative weights before the code ever runs. Encoding a precondition in a type like this is one of the most useful habits in Rust.

## Bellman-Ford

Bellman-Ford makes no assumption about weights. It repeatedly *relaxes* every edge: if going through `u` gives `v` a shorter distance, take it. After round `k`, every vertex has a distance at least as good as its shortest path of at most `k` edges. Without negative cycles there's always a shortest path that doesn't repeat a vertex, so it has at most V - 1 edges, and V - 1 rounds are enough. Each round touches every edge: O(V × E). Stopping as soon as a round changes nothing makes it much faster on most graphs.

### Negative Cycles

If a cycle's weights add up to less than zero, going around it once more always shortens a path, so no shortest path exists for the vertices on the cycle or for anything reachable from it. After V - 1 rounds, any edge that can still shorten a distance must be fed by such a cycle. But not every affected vertex has a shortenable edge at that point: a vertex several edges past the cycle can look settled. So detection has two steps:

1. Find every vertex with an incoming edge that can still shorten its distance.
2. Mark everything reachable from those vertices with a breadth- or depth-first search.

Negative cycles the source can't reach don't matter, which is why relaxation skips edges from unreached vertices. Code that represents "unreached" with a big number like `1e9` has to be careful here: `1e9 + (-5)` is less than `1e9`, so a naive comparison "improves" vertices that were never reached.

## Enums Instead of Sentinel Values

The Go version of this challenge returns distances with `1e9` meaning "unreachable", predecessors with `-1` meaning "none", and a separate `[]bool` saying which distances can be trusted. All three conventions have to be known and checked by every caller. The Rust version puts the cases in the types:

```rust
pub enum Distance {
    Finite(i64),
    Unreachable,
    NegativeInfinity,
}
```

A `match` on a `Distance` has to handle all three cases, and there's no way to use an unreachable vertex's distance as a number by accident. `Option<usize>` does the same for `previous`.

## Comparing the Algorithms

| Algorithm | Edge weights | Time |
|-----------|--------------|------|
| Breadth-first search | all equal | O(V + E) |
| Dijkstra with a binary heap | non-negative | O((V + E) log V) |
| Bellman-Ford | any, and it finds negative cycles | O(V × E) |

Related algorithms worth knowing:

- **0-1 BFS:** when weights are only 0 or 1, use a `VecDeque` and push 0-weight neighbors to the front and 1-weight neighbors to the back. O(V + E).
- **A\*:** Dijkstra plus an estimate of the remaining distance to one target, which makes it explore far fewer vertices. Common in games and maps.
- **Floyd-Warshall:** shortest paths between all pairs of vertices in O(V³).
- **Johnson's algorithm:** all pairs on a sparse graph with negative edges. Bellman-Ford computes a potential `p` for each vertex, every weight `w(u, v)` becomes `w(u, v) + p(u) - p(v)`, which is never negative, and then Dijkstra runs from every vertex. The tests use the same trick in reverse to generate graphs with negative edges but no negative cycles.

For real projects, the `petgraph` crate has graph types and implementations of these algorithms.

## Coming from Go

If you solved this challenge in the Go track:

- **Queues:** in Go, `queue = queue[1:]` is O(1) because it only moves the slice's start. `Vec::remove(0)` in Rust shifts every remaining element, so it's O(n). Use `VecDeque`.
- **Priority queues:** Go's `container/heap` needs a type with `Len`, `Less`, `Swap`, `Push` and `Pop` methods. Rust's `BinaryHeap` works with any `Ord` type, and `Reverse` flips the order.
- **Sentinels:** `math.MaxInt32` and `-1` become `Option` and enums, as described above. You can't forget to check for them, because the compiler won't let you use the value without handling the other cases.
- **Graph input:** Go's `graph [][]int` and `weights [][]int` must have the same shape; `Vec<Vec<(usize, u64)>>` can't be out of step.

## Further Reading

- [`std::collections::binary_heap`](https://doc.rust-lang.org/std/collections/binary_heap/index.html), whose module documentation walks through a Dijkstra implementation
- [`std::collections::VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) and [`std::cmp::Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)
- [Dijkstra's algorithm on Wikipedia](https://en.wikipedia.org/wiki/Dijkstra%27s_algorithm)
- [Bellman–Ford algorithm on Wikipedia](https://en.wikipedia.org/wiki/Bellman%E2%80%93Ford_algorithm)
- [The `petgraph` crate](https://docs.rs/petgraph)
