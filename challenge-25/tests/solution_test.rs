use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use challenge_25::Distance::{self, Finite, NegativeInfinity, Unreachable};
use challenge_25::{ShortestPaths, bellman_ford, breadth_first_search, dijkstra};

/// `graph[u]` lists `(v, weight)` for every edge from `u`.
type Weighted = Vec<Vec<(usize, u64)>>;
type Signed = Vec<Vec<(usize, i64)>>;

fn sample_graph() -> Vec<Vec<usize>> {
    vec![
        vec![1, 2],
        vec![0, 3, 4],
        vec![0, 5],
        vec![1],
        vec![1],
        vec![2],
    ]
}

fn sample_weighted_graph() -> Weighted {
    vec![
        vec![(1, 5), (2, 10)],
        vec![(0, 5), (3, 3), (4, 2)],
        vec![(0, 10), (5, 2)],
        vec![(1, 3)],
        vec![(1, 2)],
        vec![(2, 2)],
    ]
}

/// Which vertices the source can reach.
fn reachable_from(graph: &[Vec<(usize, i64)>], source: usize) -> Vec<bool> {
    let mut seen = vec![false; graph.len()];
    seen[source] = true;
    let mut stack = vec![source];
    while let Some(u) = stack.pop() {
        for &(v, _) in &graph[u] {
            if !seen[v] {
                seen[v] = true;
                stack.push(v);
            }
        }
    }
    seen
}

/// Checks distances and predecessors against the definition of shortest
/// paths, so that any correct answer passes when there are several:
///
/// - a vertex has a distance exactly when the source can reach it, and the
///   source's distance is 0;
/// - no edge leads to a vertex by a shorter path than its distance;
/// - every other reachable vertex has a previous vertex whose edge accounts
///   for its whole distance;
/// - following previous vertices from any reachable vertex leads back to the
///   source.
fn check_paths(
    call: &str,
    graph: &[Vec<(usize, i64)>],
    source: usize,
    distance: &[Option<i64>],
    previous: &[Option<usize>],
) {
    let n = graph.len();
    assert_eq!(distance.len(), n, "{call}: distance has the wrong length");
    assert_eq!(previous.len(), n, "{call}: previous has the wrong length");
    assert_eq!(distance[source], Some(0), "{call}: the source's distance");
    assert_eq!(
        previous[source], None,
        "{call}: the source's previous vertex"
    );

    let reachable = reachable_from(graph, source);
    for (v, (d, &is_reachable)) in distance.iter().zip(&reachable).enumerate() {
        let can = if is_reachable { "can" } else { "can't" };
        assert_eq!(
            d.is_some(),
            is_reachable,
            "{call}: the source {can} reach vertex {v}, but its distance is {d:?}"
        );
    }

    for (u, edges) in graph.iter().enumerate() {
        let Some(du) = distance[u] else { continue };
        for &(v, weight) in edges {
            if let Some(dv) = distance[v] {
                assert!(
                    dv <= du + weight,
                    "{call}: distance[{v}] is {dv}, but going through {u} costs only {du} + {weight}"
                );
            }
        }
    }

    let mut children = vec![Vec::new(); n];
    for (v, (&d, &p)) in distance.iter().zip(previous).enumerate() {
        if v == source {
            continue;
        }
        match (d, p) {
            (None, None) => {}
            (None, Some(u)) => {
                panic!("{call}: vertex {v} is unreachable, but previous[{v}] is {u}")
            }
            (Some(_), None) => panic!("{call}: vertex {v} is reachable, but previous[{v}] is None"),
            (Some(dv), Some(u)) => {
                let explained = distance[u].is_some_and(|du| {
                    graph[u]
                        .iter()
                        .any(|&(to, weight)| to == v && du + weight == dv)
                });
                assert!(
                    explained,
                    "{call}: previous[{v}] is {u}, but no edge from {u} to {v} explains distance[{v}] = {dv}"
                );
                children[u].push(v);
            }
        }
    }

    let mut on_tree = vec![false; n];
    on_tree[source] = true;
    let mut stack = vec![source];
    while let Some(u) = stack.pop() {
        for &v in &children[u] {
            if !on_tree[v] {
                on_tree[v] = true;
                stack.push(v);
            }
        }
    }
    for (v, (&is_reachable, &on_tree)) in reachable.iter().zip(&on_tree).enumerate() {
        assert!(
            !is_reachable || on_tree,
            "{call}: following previous from vertex {v} never gets back to the source"
        );
    }
}

fn check_bfs_result(
    call: &str,
    graph: &[Vec<usize>],
    source: usize,
    paths: &ShortestPaths<Option<usize>>,
) {
    let weighted: Signed = graph
        .iter()
        .map(|edges| edges.iter().map(|&v| (v, 1)).collect())
        .collect();
    let distance: Vec<Option<i64>> = paths.distance.iter().map(|d| d.map(|d| d as i64)).collect();
    check_paths(call, &weighted, source, &distance, &paths.previous);
}

fn check_dijkstra_result(
    call: &str,
    graph: &[Vec<(usize, u64)>],
    source: usize,
    paths: &ShortestPaths<Option<u64>>,
) {
    let distance: Vec<Option<i64>> = paths.distance.iter().map(|d| d.map(|d| d as i64)).collect();
    check_paths(call, &signed(graph), source, &distance, &paths.previous);
}

fn check_bellman_ford_result(
    call: &str,
    graph: &[Vec<(usize, i64)>],
    source: usize,
    paths: &ShortestPaths<Distance>,
) {
    let distance: Vec<Option<i64>> = paths
        .distance
        .iter()
        .enumerate()
        .map(|(v, d)| match *d {
            Finite(d) => Some(d),
            Unreachable => None,
            NegativeInfinity => {
                panic!(
                    "{call}: vertex {v} is NegativeInfinity, but this graph has no negative cycles"
                )
            }
        })
        .collect();
    check_paths(call, graph, source, &distance, &paths.previous);
}

fn signed(graph: &[Vec<(usize, u64)>]) -> Signed {
    graph
        .iter()
        .map(|edges| edges.iter().map(|&(v, w)| (v, w as i64)).collect())
        .collect()
}

/// A small deterministic pseudo-random generator (xorshift), so the graphs are
/// the same on every run.
struct XorShift(u64);

impl XorShift {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }
}

/// A random directed graph. Edges can repeat, and loop back to where they
/// start.
fn random_graph(
    random: &mut XorShift,
    vertices: usize,
    edges: usize,
    max_weight: usize,
) -> Weighted {
    let mut graph = vec![Vec::new(); vertices];
    for _ in 0..edges {
        let (from, to) = (random.below(vertices), random.below(vertices));
        let weight = random.below(max_weight + 1) as u64;
        graph[from].push((to, weight));
    }
    graph
}

/// 500 graphs of up to 12 vertices, with weights from 0 to 9, and a source for
/// each.
fn generated_graphs() -> Vec<(Weighted, usize)> {
    let mut random = XorShift(0x2545_f491_4f6c_dd1d);
    (0..500)
        .map(|_| {
            let vertices = 1 + random.below(12);
            let edges = random.below(3 * vertices + 1);
            let graph = random_graph(&mut random, vertices, edges, 9);
            let source = random.below(vertices);
            (graph, source)
        })
        .collect()
}

/// Gives every vertex a random potential `p` and changes each edge's weight
/// from `w` to `w + p(from) - p(to)`. Many edges become negative, but every
/// cycle keeps its total weight, so there are no negative cycles.
fn with_potentials(graph: &[Vec<(usize, u64)>], random: &mut XorShift) -> Signed {
    let potential: Vec<i64> = (0..graph.len()).map(|_| random.below(100) as i64).collect();
    graph
        .iter()
        .enumerate()
        .map(|(u, edges)| {
            edges
                .iter()
                .map(|&(v, w)| (v, w as i64 + potential[u] - potential[v]))
                .collect()
        })
        .collect()
}

fn finishes_within<T: Send + 'static>(
    seconds: u64,
    what: &str,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    match rx.recv_timeout(Duration::from_secs(seconds)) {
        Ok(value) => value,
        Err(RecvTimeoutError::Timeout) => panic!("{what} took longer than {seconds}s"),
        Err(RecvTimeoutError::Disconnected) => panic!("{what} panicked"),
    }
}

#[test]
fn bfs_sample_graph() {
    assert_eq!(
        breadth_first_search(&sample_graph(), 0),
        ShortestPaths {
            distance: vec![Some(0), Some(1), Some(1), Some(2), Some(2), Some(2)],
            previous: vec![None, Some(0), Some(0), Some(1), Some(1), Some(2)],
        }
    );
}

#[test]
fn bfs_unreachable_vertices() {
    // Two separate pairs of vertices.
    assert_eq!(
        breadth_first_search(&[vec![1], vec![0], vec![3], vec![2]], 0),
        ShortestPaths {
            distance: vec![Some(0), Some(1), None, None],
            previous: vec![None, Some(0), None, None],
        }
    );
    // Vertex 3 has no edges at all.
    assert_eq!(
        breadth_first_search(&[vec![1, 2], vec![0], vec![0], vec![]], 0),
        ShortestPaths {
            distance: vec![Some(0), Some(1), Some(1), None],
            previous: vec![None, Some(0), Some(0), None],
        }
    );
    // Edges only go one way, and the source doesn't have to be vertex 0.
    assert_eq!(
        breadth_first_search(&[vec![1], vec![2], vec![3], vec![4], vec![]], 2),
        ShortestPaths {
            distance: vec![None, None, Some(0), Some(1), Some(2)],
            previous: vec![None, None, None, Some(2), Some(3)],
        }
    );
}

#[test]
fn bfs_on_generated_graphs() {
    for (graph, source) in generated_graphs() {
        let graph: Vec<Vec<usize>> = graph
            .iter()
            .map(|edges| edges.iter().map(|&(v, _)| v).collect())
            .collect();
        let paths = breadth_first_search(&graph, source);
        let call = format!("breadth_first_search(&{graph:?}, {source})");
        check_bfs_result(&call, &graph, source, &paths);
    }
}

#[test]
fn bfs_runs_in_linear_time() {
    // One vertex with an edge to each of a million others, so the queue holds
    // a million vertices at once. Removing from the front of a Vec shifts
    // everything behind it, which turns this into trillions of byte moves.
    let paths = finishes_within(5, "breadth_first_search on a million vertices", || {
        let mut graph = vec![Vec::new(); 1_000_001];
        graph[0] = (1..=1_000_000).collect();
        breadth_first_search(&graph, 0)
    });
    assert_eq!(paths.distance[0], Some(0));
    assert!(
        paths.distance[1..].iter().all(|&d| d == Some(1)),
        "every other vertex is one edge from the source"
    );
    assert!(
        paths.previous[1..].iter().all(|&p| p == Some(0)),
        "every other vertex is reached straight from the source"
    );
}

#[test]
fn dijkstra_sample_graph() {
    assert_eq!(
        dijkstra(&sample_weighted_graph(), 0),
        ShortestPaths {
            distance: vec![Some(0), Some(5), Some(10), Some(8), Some(7), Some(12)],
            previous: vec![None, Some(0), Some(0), Some(1), Some(1), Some(2)],
        }
    );
}

#[test]
fn dijkstra_unreachable_vertices_and_zero_weights() {
    assert_eq!(
        dijkstra(&[vec![(1, 5)], vec![(0, 5)], vec![(3, 2)], vec![(2, 2)]], 0),
        ShortestPaths {
            distance: vec![Some(0), Some(5), None, None],
            previous: vec![None, Some(0), None, None],
        }
    );
    assert_eq!(
        dijkstra(
            &[
                vec![(1, 10)],
                vec![(2, 20)],
                vec![(3, 30)],
                vec![(4, 40)],
                vec![]
            ],
            0
        )
        .distance,
        [Some(0), Some(10), Some(30), Some(60), Some(100)]
    );
    // Every path here has length 0, and 3 can be reached through 1 or 2.
    let graph = vec![vec![(1, 0), (2, 0)], vec![(3, 0)], vec![(3, 0)], vec![]];
    let paths = dijkstra(&graph, 0);
    assert_eq!(paths.distance, [Some(0); 4]);
    check_dijkstra_result("dijkstra with zero weights", &graph, 0, &paths);
}

#[test]
fn dijkstra_prefers_lighter_paths_with_more_edges() {
    // The edge 0 -> 1 costs 10, but going through 2 and 3 costs 3.
    assert_eq!(
        dijkstra(
            &[vec![(1, 10), (2, 1)], vec![], vec![(3, 1)], vec![(1, 1)]],
            0
        ),
        ShortestPaths {
            distance: vec![Some(0), Some(3), Some(1), Some(2)],
            previous: vec![None, Some(3), Some(0), Some(2)],
        }
    );
    // Parallel edges and loops.
    assert_eq!(
        dijkstra(&[vec![(1, 5), (1, 2), (0, 0)], vec![(1, 0)]], 0),
        ShortestPaths {
            distance: vec![Some(0), Some(2)],
            previous: vec![None, Some(0)],
        }
    );
}

#[test]
fn dijkstra_on_generated_graphs() {
    for (graph, source) in generated_graphs() {
        let paths = dijkstra(&graph, source);
        let call = format!("dijkstra(&{graph:?}, {source})");
        check_dijkstra_result(&call, &graph, source, &paths);
    }
}

#[test]
fn dijkstra_runs_in_n_log_n() {
    // 200,000 vertices and 600,000 edges. A priority queue makes this a few
    // million steps; scanning every vertex for the closest one makes it tens
    // of billions.
    let graph = random_graph(
        &mut XorShift(0x9e37_79b9_7f4a_7c15),
        200_000,
        600_000,
        1_000,
    );
    let input = graph.clone();
    let paths = finishes_within(5, "dijkstra on 200,000 vertices", move || {
        dijkstra(&input, 0)
    });
    check_dijkstra_result("dijkstra on 200,000 vertices", &graph, 0, &paths);
}

#[test]
fn bellman_ford_sample_graph() {
    let graph = vec![
        vec![(1, 6), (2, 7)],
        vec![(3, 5)],
        vec![(1, -2), (3, 4)],
        vec![(4, 2)],
        vec![],
    ];
    assert_eq!(
        bellman_ford(&graph, 0),
        ShortestPaths {
            distance: vec![Finite(0), Finite(5), Finite(7), Finite(10), Finite(12)],
            previous: vec![None, Some(2), Some(0), Some(1), Some(3)],
        }
    );
    assert_eq!(
        bellman_ford(&[vec![(1, -5)], vec![(2, 10)], vec![(3, -3)], vec![]], 0).distance,
        [Finite(0), Finite(-5), Finite(5), Finite(2)]
    );
    // The cycle 0 -> 1 -> 0 has total weight 3, and the source can't reach 2
    // or 3.
    assert_eq!(
        bellman_ford(
            &[vec![(1, 5)], vec![(0, -2)], vec![(3, 2)], vec![(2, -1)]],
            0
        ),
        ShortestPaths {
            distance: vec![Finite(0), Finite(5), Unreachable, Unreachable],
            previous: vec![None, Some(0), None, None],
        }
    );
}

#[test]
fn bellman_ford_negative_cycle() {
    // 1 -> 2 -> 3 -> 1 has total weight 2 + 2 - 7 = -3.
    let graph = vec![vec![(1, 2)], vec![(2, 2)], vec![(3, 2)], vec![(1, -7)]];
    assert_eq!(
        bellman_ford(&graph, 0),
        ShortestPaths {
            distance: vec![
                Finite(0),
                NegativeInfinity,
                NegativeInfinity,
                NegativeInfinity
            ],
            previous: vec![None; 4],
        }
    );
}

#[test]
fn bellman_ford_marks_everything_reachable_from_a_negative_cycle() {
    // The cycle 1 -> 2 -> 1 (total -2) leads on to 3 -> 4 -> 5. The source
    // reaches 6 without going near the cycle.
    let graph = vec![
        vec![(1, 1), (6, 4)],
        vec![(2, 1)],
        vec![(1, -3), (3, 1)],
        vec![(4, 1)],
        vec![(5, 1)],
        vec![],
        vec![],
    ];
    let mut distance = vec![NegativeInfinity; 7];
    (distance[0], distance[6]) = (Finite(0), Finite(4));
    let mut previous = vec![None; 7];
    previous[6] = Some(0);
    assert_eq!(
        bellman_ford(&graph, 0),
        ShortestPaths { distance, previous }
    );

    // The cycle 9 -> 8 -> 7 -> 6 -> 5 -> 9 (total -1), with edges from it to
    // 1, 2 and 3.
    let graph = vec![
        vec![(9, 0), (4, 2)],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![(9, -5)],
        vec![(5, 1), (3, 1)],
        vec![(6, 1), (2, 1)],
        vec![(7, 1), (1, 1)],
        vec![(8, 1)],
    ];
    let mut distance = vec![NegativeInfinity; 10];
    (distance[0], distance[4]) = (Finite(0), Finite(2));
    let mut previous = vec![None; 10];
    previous[4] = Some(0);
    assert_eq!(
        bellman_ford(&graph, 0),
        ShortestPaths { distance, previous }
    );

    // A loop with a negative weight is a negative cycle too.
    let graph = vec![vec![(1, 1), (3, 1)], vec![(1, -1), (2, 1)], vec![], vec![]];
    assert_eq!(
        bellman_ford(&graph, 0),
        ShortestPaths {
            distance: vec![Finite(0), NegativeInfinity, NegativeInfinity, Finite(1)],
            previous: vec![None, None, None, Some(0)],
        }
    );
}

#[test]
fn bellman_ford_ignores_negative_cycles_it_cannot_reach() {
    let graph = vec![vec![(1, 3)], vec![], vec![(3, 1)], vec![(2, -5)]];
    assert_eq!(
        bellman_ford(&graph, 0),
        ShortestPaths {
            distance: vec![Finite(0), Finite(3), Unreachable, Unreachable],
            previous: vec![None, Some(0), None, None],
        }
    );
}

#[test]
fn bellman_ford_source_on_a_negative_cycle() {
    // 0 -> 1 -> 0 has total weight -1, so not even the source has a shortest
    // path: going around once more is always shorter.
    let graph = vec![vec![(1, 1)], vec![(0, -2), (2, 5)], vec![], vec![]];
    assert_eq!(
        bellman_ford(&graph, 0),
        ShortestPaths {
            distance: vec![
                NegativeInfinity,
                NegativeInfinity,
                NegativeInfinity,
                Unreachable
            ],
            previous: vec![None; 4],
        }
    );
}

#[test]
fn bellman_ford_on_generated_graphs() {
    let mut random = XorShift(0x5851_f42d_4c95_7f2d);
    for (graph, source) in generated_graphs() {
        let graph = with_potentials(&graph, &mut random);
        let paths = bellman_ford(&graph, source);
        let call = format!("bellman_ford(&{graph:?}, {source})");
        check_bellman_ford_result(&call, &graph, source, &paths);
    }

    let graph = with_potentials(&random_graph(&mut random, 2_000, 8_000, 100), &mut random);
    let input = graph.clone();
    let paths = finishes_within(5, "bellman_ford on 2,000 vertices", move || {
        bellman_ford(&input, 0)
    });
    check_bellman_ford_result("bellman_ford on 2,000 vertices", &graph, 0, &paths);
}
