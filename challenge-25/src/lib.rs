/// Shortest paths from one source vertex to every vertex of a graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortestPaths<D> {
    /// `distance[v]` is the length of a shortest path from the source to `v`.
    pub distance: Vec<D>,
    /// `previous[v]` is the vertex just before `v` on that path. It's `None`
    /// for the source, and for vertices that have no shortest path.
    pub previous: Vec<Option<usize>>,
}

/// The shortest distance to a vertex in a graph whose edges can be negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distance {
    /// The shortest path has this total weight.
    Finite(i64),
    /// No path leads to the vertex.
    Unreachable,
    /// Paths to the vertex can go around a negative cycle as often as they
    /// like, so none of them is the shortest.
    NegativeInfinity,
}

/// Shortest paths by number of edges. `graph[u]` lists the vertices that `u`
/// has an edge to.
pub fn breadth_first_search(graph: &[Vec<usize>], source: usize) -> ShortestPaths<Option<usize>> {
    todo!(
        "search a graph of {} vertices from vertex {source}",
        graph.len()
    )
}

/// Shortest paths by total weight. `graph[u]` lists `(v, weight)` for every
/// edge from `u`, and weights can't be negative.
pub fn dijkstra(graph: &[Vec<(usize, u64)>], source: usize) -> ShortestPaths<Option<u64>> {
    todo!(
        "run Dijkstra on {} vertices from vertex {source}",
        graph.len()
    )
}

/// Shortest paths by total weight when weights can be negative. `graph[u]`
/// lists `(v, weight)` for every edge from `u`.
pub fn bellman_ford(graph: &[Vec<(usize, i64)>], source: usize) -> ShortestPaths<Distance> {
    todo!(
        "run Bellman-Ford on {} vertices from vertex {source}",
        graph.len()
    )
}
