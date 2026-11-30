# Hints for Graph Algorithms: Shortest Paths

## Hint 1: `None` Means "Not Reached Yet"
Start with `vec![None; graph.len()]` for both `distance` and `previous`, and set the source's distance to `Some(0)`. In the breadth-first search, `distance[v].is_none()` tells you whether `v` has been seen, so you don't need a separate `visited` vector.

## Hint 2: A Real Queue
`std::collections::VecDeque` gives you `push_back` and `pop_front` in O(1). `Vec::remove(0)` works too, but it shifts every element behind the first one, so a queue of a million vertices makes it painfully slow.

## Hint 3: Record a Vertex When You Discover It
In the breadth-first search, set `distance[v]` and `previous[v]` when you first see `v` and push it, not when you pop it. The first time you see a vertex is always along a shortest path, and setting it right away stops the same vertex from being queued again.

## Hint 4: A Min-Heap From a Max-Heap
`BinaryHeap` pops the largest item first. Wrap entries in `std::cmp::Reverse` to get the smallest instead: `heap.push(Reverse((distance, vertex)))`. Tuples compare by their first field, so the closest vertex comes out first.

## Hint 5: Skip Stale Entries
`BinaryHeap` can't lower the priority of an entry that's already in it. When you find a shorter distance to `v`, push a new entry, and when an entry comes off the heap with a distance that's no longer `distance[u]`, skip it:

```rust
while let Some(Reverse((d, u))) = heap.pop() {
    if distance[u] != Some(d) {
        continue;
    }
    // relax the edges out of u
}
```

## Hint 6: Bellman-Ford's Rounds
Relax every edge, `graph.len() - 1` times. Skip edges that start at a vertex you haven't reached: `let Some(du) = distance[u] else { continue };`. If a whole round changes nothing, you can stop early.

## Hint 7: Everything Downstream of a Negative Cycle
After those rounds, an edge `u -> v` that can still shorten `distance[v]` means `v` is affected by a negative cycle. So is everything `v` can reach, and some of those vertices may not have a shortenable edge of their own yet. Collect the vertices with a shortenable edge, then run a breadth- or depth-first search from them to mark everything they reach.

## Hint 8: Building the Result
Turn each `Option<i64>`, together with whether the vertex is affected, into a `Distance` with a `match`, and set `previous` to `None` for affected vertices. If the source is on a negative cycle, it's affected too.
