# Learning Materials for Concurrent Graph BFS Queries

## Breadth-First Search

BFS explores a graph in layers: first the start node, then everything one edge away, then everything two edges away, and so on. The standard implementation uses a FIFO queue and a set of nodes already seen:

```rust
use std::collections::{HashSet, VecDeque};

let mut seen = HashSet::from([start]);
let mut queue = VecDeque::from([start]);

while let Some(node) = queue.pop_front() {
    // visit `node` here
    for &next in edges_of(node) {
        if seen.insert(next) {      // true only the first time we see `next`
            queue.push_back(next);
        }
    }
}
```

Two details matter. Mark nodes as seen when you *enqueue* them, or a node reachable from two parents is queued twice. And take from the front: `pop_back` turns the same loop into a depth-first search, which visits nodes in a different order.

BFS is O(V + E): each node is queued once and each edge is looked at once.

## Threads in the Standard Library

`std::thread::spawn` starts an OS thread running a closure:

```rust
let handle = std::thread::spawn(|| expensive_work());
let result = handle.join().unwrap(); // wait for it and take its return value
```

The closure must be `'static`: it can't borrow local variables, because nothing stops the thread from outliving them. You'd have to move owned data in, usually wrapped in `Arc` so several threads can share it.

`std::thread::scope` removes that restriction. Threads spawned inside a scope can borrow from the enclosing function, because the scope joins all of them before it returns:

```rust
let words = vec!["alpha", "beta", "gamma"];
let total_len = std::thread::scope(|s| {
    let a = s.spawn(|| words[..2].iter().map(|w| w.len()).sum::<usize>());
    let b = s.spawn(|| words[2..].iter().map(|w| w.len()).sum::<usize>());
    a.join().unwrap() + b.join().unwrap()
});
```

For work with a clear beginning and end, like a batch of queries, scoped threads are usually the simplest tool.

## `Send` and `Sync`

These two marker traits are how the compiler rules out data races:

- `T: Send` means a value of type `T` can be moved to another thread.
- `T: Sync` means a `&T` can be shared between threads. (Formally: `&T` is `Send`.)

Most types are both. Notable exceptions: `Rc<T>` is neither (its reference count isn't atomic), and `Cell`/`RefCell` are `Send` but not `Sync` (their interior mutability isn't thread-safe). `Mutex<T>` is what makes a `Send` type shareable: it's `Sync` as long as `T: Send`.

In this challenge every worker reads the graph through a shared reference, so the graph type must be `Sync`. The signature says so with `impl Graph + Sync`. If someone passes a graph that uses a `RefCell` internally, they get a compile error instead of a race.

## Handing Out Work

Three common ways to split a batch between workers:

1. **Chunks:** `queries.chunks(len.div_ceil(workers))` gives each worker a fixed slice. Simple, but if one chunk happens to hold the expensive queries, the other workers sit idle.
2. **A shared counter:** an `AtomicUsize` that each worker bumps with `fetch_add(1, Ordering::Relaxed)` to claim the next index. No locks, and fast workers naturally take more work. `Relaxed` is enough because each index only needs to be claimed once; the results travel back through `join`, which already synchronizes.
3. **A channel of jobs:** an `mpsc` channel with the receiver behind a `Mutex`. The most flexible, since producers can keep adding work, but it has a classic trap:

```rust
// Holds the lock for the whole loop body: the workers take turns instead of running in parallel.
while let Ok(query) = rx.lock().unwrap().recv() {
    run(query);
}

// Releases the lock as soon as the job is received.
loop {
    let Ok(query) = rx.lock().unwrap().recv() else { break };
    run(query);
}
```

Temporaries in a `while let` (or `match`) condition, like the `MutexGuard` returned by `lock()`, live until the end of the body. In the second version the guard is dropped at the end of the `let` statement.

## Returning Results Instead of Sharing a Map

You could give every worker access to a `Mutex<HashMap<..>>` and insert as they go. It works, but every insert takes the lock. Since each thread's closure can return a value, it's simpler to let each worker build its own `Vec` of results and combine them after `join`:

```rust
let maps: Vec<Vec<(u32, Vec<u32>)>> = handles.into_iter().map(|h| h.join().unwrap()).collect();
```

No shared mutable state, nothing to lock.

## In Real Projects

For data-parallel work like this, most Rust code reaches for [rayon](https://docs.rs/rayon), which keeps a thread pool and does the splitting for you:

```rust
use rayon::prelude::*;

let results: HashMap<u32, Vec<u32>> = queries.par_iter().map(|&q| (q, bfs(graph, q))).collect();
```

Writing the pool by hand once is still the best way to understand what rayon does.

## Coming from Go

If you solved this challenge in the Go track:

- **Workers:** Go's version is usually a jobs channel, a results channel and a `sync.WaitGroup`. In Rust, `thread::scope` plays the role of the `WaitGroup` (it waits for every thread), and returning values from the thread closures replaces the results channel.
- **Shared maps:** writing to one Go `map` from several goroutines crashes at runtime with `fatal error: concurrent map writes`, if you're unlucky enough to hit it in testing. In Rust the same code doesn't compile: mutating the map from several threads needs a lock, and the compiler knows it.
- **Data races:** Go finds them at runtime with `go test -race`. Rust rejects them at compile time through `Send` and `Sync`. Deadlocks and logic races (like holding a lock too long) are still your problem in both.
- **Cost of a worker:** goroutines are cheap enough that people spawn one per query. OS threads aren't free (each gets a 2 MiB stack by default), which is why the worker limit matters more here. For thousands of concurrent I/O tasks, Rust uses async runtimes; see the tokio crate track.

## Further Reading

- [The Rust Book: Using Threads to Run Code Simultaneously](https://doc.rust-lang.org/book/ch16-01-threads.html)
- [The Rust Book: Extensible Concurrency with `Send` and `Sync`](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)
- [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html)
- [`std::sync::atomic::AtomicUsize`](https://doc.rust-lang.org/std/sync/atomic/struct.AtomicUsize.html)
- [Rust Atomics and Locks](https://marabos.nl/atomics/) by Mara Bos, free to read online
