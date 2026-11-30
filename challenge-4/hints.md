# Hints for Concurrent Graph BFS Queries

## Hint 1: Start with a Sequential `bfs`
BFS needs a queue and a record of what you've already seen. `std::collections::VecDeque` is the queue (`push_back` / `pop_front`), and a `HashSet<u32>` tracks visited nodes. Get `bfs` passing its tests before you touch threads.

## Hint 2: Mark Nodes When You Enqueue Them
If you mark a node as visited only when you take it out of the queue, a node with two parents gets queued twice. `HashSet::insert` returns `true` only when the value wasn't there yet, which makes "check and mark" a single call.

## Hint 3: Threads That Borrow
`std::thread::spawn` needs `'static` data, and your graph and queries are borrowed. `std::thread::scope` creates threads that may borrow from the surrounding function, because it guarantees they all finish before `scope` returns.

## Hint 4: Why the Signature Says `Sync`
Every worker reads the same graph through a shared reference. A `&T` may only be sent to another thread if `T: Sync`. That's what `impl Graph + Sync` promises; without it, the code wouldn't compile.

## Hint 5: Handing Out the Work
Some options: split `queries` into `chunks`, give the workers a channel of jobs, or share an `AtomicUsize` that each worker increments with `fetch_add` to claim the next query index. The atomic needs no lock and balances the load, because a worker that finishes early just claims more.

If you go with a `Mutex<Receiver<_>>`, watch out: `while let Ok(q) = rx.lock().unwrap().recv() { ... }` keeps the lock for the whole loop body, so only one worker searches at a time. Receive the job in its own statement.

## Hint 6: Collecting Results Without a Shared Map
Each worker can build its own `Vec<(u32, Vec<u32>)>` and return it from the thread closure. `JoinHandle::join` hands it back, and you collect all the pairs into a `HashMap`. No `Mutex<HashMap>` needed.

## Hint 7: The Shape of the Concurrent Part
```rust
let next = AtomicUsize::new(0);
thread::scope(|scope| {
    let handles: Vec<_> = (0..num_workers.min(queries.len()))
        .map(|_| {
            scope.spawn(|| {
                let mut found = Vec::new();
                while let Some(&start) = queries.get(next.fetch_add(1, Ordering::Relaxed)) {
                    found.push((start, bfs(graph, start)));
                }
                found
            })
        })
        .collect();
    // join every handle and collect the pairs into the result map
})
```
