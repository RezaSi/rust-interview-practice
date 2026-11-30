use std::collections::{HashMap, HashSet};
use std::sync::{Condvar, Mutex};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use challenge_4::{Graph, bfs, concurrent_bfs_queries};

fn graph(edges: &[(u32, &[u32])]) -> HashMap<u32, Vec<u32>> {
    edges
        .iter()
        .map(|&(node, next)| (node, next.to_vec()))
        .collect()
}

/// 0 -> 1, 2   1 -> 2, 3   2 -> 3   3 -> 4   5 -> 2
fn sample_graph() -> HashMap<u32, Vec<u32>> {
    graph(&[
        (0, &[1, 2]),
        (1, &[2, 3]),
        (2, &[3]),
        (3, &[4]),
        (4, &[]),
        (5, &[2]),
    ])
}

/// 0 -> 1 -> 2 -> ... -> size - 1
fn line_graph(size: u32) -> HashMap<u32, Vec<u32>> {
    (0..size)
        .map(|n| (n, if n + 1 < size { vec![n + 1] } else { vec![] }))
        .collect()
}

/// Every node has an edge to every other node, listed in descending order.
fn dense_graph(size: u32) -> HashMap<u32, Vec<u32>> {
    (0..size)
        .map(|n| (n, (0..size).rev().filter(|&m| m != n).collect()))
        .collect()
}

/// Wraps a graph and records which threads call it.
///
/// The first search to reach the graph waits (at most two seconds) until a
/// second search is inside it too. That proves two searches really ran at the
/// same time without depending on how fast the machine is.
struct RecordingGraph {
    inner: HashMap<u32, Vec<u32>>,
    state: Mutex<Recording>,
    second_arrived: Condvar,
}

#[derive(Default)]
struct Recording {
    inside: usize,
    max_inside: usize,
    threads: HashSet<ThreadId>,
    done_waiting: bool,
}

impl RecordingGraph {
    fn new(inner: HashMap<u32, Vec<u32>>) -> Self {
        Self {
            inner,
            state: Mutex::default(),
            second_arrived: Condvar::new(),
        }
    }
}

impl Graph for RecordingGraph {
    fn neighbors(&self, node: u32) -> &[u32] {
        let mut state = self.state.lock().unwrap();
        state.threads.insert(thread::current().id());
        state.inside += 1;
        state.max_inside = state.max_inside.max(state.inside);
        if state.inside >= 2 {
            state.done_waiting = true;
            self.second_arrived.notify_all();
        }

        let deadline = Instant::now() + Duration::from_secs(2);
        while !state.done_waiting {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                // Nobody else showed up. Stop waiting so the test can finish.
                state.done_waiting = true;
                break;
            }
            state = self.second_arrived.wait_timeout(state, left).unwrap().0;
        }

        state.inside -= 1;
        drop(state);
        self.inner.neighbors(node)
    }
}

#[test]
fn bfs_visits_nodes_level_by_level() {
    assert_eq!(bfs(&sample_graph(), 0), [0, 1, 2, 3, 4]);
}

#[test]
fn bfs_follows_the_order_of_the_edges() {
    let g = graph(&[(0, &[3, 1, 2]), (1, &[4]), (3, &[5])]);
    assert_eq!(bfs(&g, 0), [0, 3, 1, 2, 5, 4]);
}

#[test]
fn bfs_from_a_node_without_edges() {
    assert_eq!(bfs(&sample_graph(), 4), [4]);
    assert_eq!(
        bfs(&sample_graph(), 42),
        [42],
        "unknown nodes have no edges"
    );
}

#[test]
fn bfs_visits_each_node_once() {
    let self_loop = graph(&[(0, &[0, 1]), (1, &[])]);
    assert_eq!(bfs(&self_loop, 0), [0, 1]);

    let cycle = graph(&[(0, &[1]), (1, &[2]), (2, &[0])]);
    assert_eq!(bfs(&cycle, 1), [1, 2, 0]);

    let diamond = graph(&[(0, &[1, 2]), (1, &[3]), (2, &[3]), (3, &[0])]);
    assert_eq!(bfs(&diamond, 0), [0, 1, 2, 3]);
}

#[test]
fn single_query_single_worker() {
    let results = concurrent_bfs_queries(&sample_graph(), &[0], 1);
    assert_eq!(results, HashMap::from([(0, vec![0, 1, 2, 3, 4])]));
}

#[test]
fn several_queries_several_workers() {
    let results = concurrent_bfs_queries(&sample_graph(), &[0, 1, 2, 5], 2);
    let expected = HashMap::from([
        (0, vec![0, 1, 2, 3, 4]),
        (1, vec![1, 2, 3, 4]),
        (2, vec![2, 3, 4]),
        (5, vec![5, 2, 3, 4]),
    ]);
    assert_eq!(results, expected);
}

#[test]
fn no_queries_means_no_results() {
    assert!(concurrent_bfs_queries(&sample_graph(), &[], 4).is_empty());
}

#[test]
fn zero_workers_means_no_results() {
    assert!(concurrent_bfs_queries(&sample_graph(), &[0, 1], 0).is_empty());
}

#[test]
fn more_workers_than_queries() {
    let results = concurrent_bfs_queries(&sample_graph(), &[3, 4], 16);
    assert_eq!(results, HashMap::from([(3, vec![3, 4]), (4, vec![4])]));
}

#[test]
fn duplicate_queries_appear_once() {
    let results = concurrent_bfs_queries(&sample_graph(), &[2, 2, 2, 0], 3);
    assert_eq!(results.len(), 2);
    assert_eq!(results[&2], [2, 3, 4]);
    assert_eq!(results[&0], [0, 1, 2, 3, 4]);
}

#[test]
fn empty_graph_still_visits_the_start() {
    let empty = HashMap::new();
    let results = concurrent_bfs_queries(&empty, &[7], 1);
    assert_eq!(results, HashMap::from([(7, vec![7])]));
}

#[test]
fn disconnected_components() {
    let g = graph(&[(0, &[1]), (1, &[]), (2, &[3]), (3, &[]), (4, &[])]);
    let results = concurrent_bfs_queries(&g, &[0, 2, 4], 3);
    let expected = HashMap::from([(0, vec![0, 1]), (2, vec![2, 3]), (4, vec![4])]);
    assert_eq!(results, expected);
}

#[test]
fn tree() {
    //        0
    //      /   \
    //     1     2
    //    / \   / \
    //   3   4 5   6
    let g = graph(&[(0, &[1, 2]), (1, &[3, 4]), (2, &[5, 6])]);
    let results = concurrent_bfs_queries(&g, &[0, 1, 2], 2);
    assert_eq!(results[&0], [0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(results[&1], [1, 3, 4]);
    assert_eq!(results[&2], [2, 5, 6]);
}

#[test]
fn long_line_graph() {
    let size = 10_000;
    let g = line_graph(size);
    let queries: Vec<u32> = (0..size).step_by(1_000).collect();

    let results = concurrent_bfs_queries(&g, &queries, 4);

    assert_eq!(results.len(), queries.len());
    for &start in &queries {
        let expected: Vec<u32> = (start..size).collect();
        assert_eq!(results[&start], expected, "BFS from {start}");
    }
}

#[test]
fn dense_graph_with_many_queries() {
    let size = 60;
    let g = dense_graph(size);
    let queries: Vec<u32> = (0..size).collect();

    let results = concurrent_bfs_queries(&g, &queries, 8);

    for start in 0..size {
        let mut expected = vec![start];
        expected.extend((0..size).rev().filter(|&m| m != start));
        assert_eq!(results[&start], expected, "BFS from {start}");
    }
}

#[test]
fn searches_run_in_parallel() {
    let g = RecordingGraph::new(sample_graph());

    let results = concurrent_bfs_queries(&g, &[0, 1, 2, 5], 2);

    assert_eq!(results[&5], [5, 2, 3, 4]);
    let state = g.state.lock().unwrap();
    assert!(
        state.max_inside >= 2,
        "two searches never ran at the same time with num_workers = 2"
    );
}

#[test]
fn never_uses_more_threads_than_workers() {
    let g = RecordingGraph::new(sample_graph());
    let queries: Vec<u32> = (0..24).map(|i| i % 6).collect();

    let results = concurrent_bfs_queries(&g, &queries, 2);

    assert_eq!(results.len(), 6);
    let state = g.state.lock().unwrap();
    assert!(
        state.threads.len() <= 2,
        "{} different threads searched the graph with num_workers = 2",
        state.threads.len()
    );
}
