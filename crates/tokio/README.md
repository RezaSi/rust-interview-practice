# Tokio Challenges

Tokio is the async runtime most Rust network services run on; axum, tonic, hyper and reqwest are all built on it. These four challenges cover the parts of Tokio you use every day when writing a service, in the order you'll need them: running work as tasks, passing messages between tasks, timeouts and `select!`, and shutting a server down cleanly.

Each challenge is a small crate with starter code and tests. The tests run on Tokio's paused clock, so they can check exact timings, like "the third attempt starts at 300 ms", without waiting in real time.

## Challenge Overview

### [Challenge 1: Spawning Tasks](./challenge-1-spawning-tasks/)
**Difficulty:** Beginner | **Time:** 45-60 min

Run a batch of fetches at the same time, race several and cancel the losers, move blocking work off the runtime, and keep one panicking task from taking the others down.

**Topics:** `tokio::spawn`, `JoinHandle`, `JoinSet`, `spawn_blocking`, cancelling by dropping, panics in tasks

### [Challenge 2: Channels](./challenge-2-channels/)
**Difficulty:** Intermediate | **Time:** 60-90 min

Build an actor that owns its state, a fixed number of workers fed from a bounded queue, and a topic that broadcasts events to every subscriber.

**Topics:** `mpsc`, `oneshot`, `broadcast`, actors, backpressure, sharing one receiver between workers

### [Challenge 3: Timeouts and Select](./challenge-3-timeouts-and-select/)
**Difficulty:** Intermediate | **Time:** 60-90 min

Put a time limit on a future, retry with capped exponential backoff, send a backup request when the first one is slow, and group a stream of items into batches by size and by time.

**Topics:** `timeout`, `sleep`, `select!`, pinning, cancel safety, backoff, hedged requests

### [Challenge 4: Graceful Shutdown](./challenge-4-graceful-shutdown/)
**Difficulty:** Advanced | **Time:** 90-120 min

Write a server loop with a limit on concurrent connections, then shut it down: stop accepting, tell the handlers to wrap up, give them a grace period, and abort the ones still running.

**Topics:** `CancellationToken`, `JoinSet`, aborting tasks, grace periods, concurrency limits

## Learning Path

```
Challenge 1: Spawning Tasks
        ↓
Challenge 2: Channels
        ↓
Challenge 3: Timeouts and Select
        ↓
Challenge 4: Graceful Shutdown
```

Each challenge uses what the ones before it taught, so they're best done in order. You should already be comfortable with ownership, traits and closures, and know what `async fn` and `.await` do.

## Working on a Challenge

```bash
./create_submission.sh crates/tokio/challenge-1-spawning-tasks
cd crates/tokio/challenge-1-spawning-tasks/submissions/<your-username>
cargo test
```

The first build compiles Tokio, which takes a minute. When the tests pass, open a pull request that adds only your `solution.rs`, the same as for the classic challenges. Each challenge's `hints.md` nudges you along when you're stuck, and its `learning.md` explains the ideas behind it.

## Patterns You'll Use Throughout

### A Task Owns What It Uses

```rust
let client = Arc::clone(&client);
let handle = tokio::spawn(async move { client.get(&url).await });
```

A spawned task can outlive the function that started it, so it can't borrow from it. Clone the `Arc`, move the clone in, and the compiler is satisfied.

### Waiting on Several Things at Once

```rust
tokio::select! {
    Some(message) = inbox.recv() => handle(message).await,
    () = shutdown.cancelled() => return,
}
```

### Testing With a Paused Clock

```rust
#[tokio::test(start_paused = true)]
async fn retries_after_100_ms() {
    let start = tokio::time::Instant::now();
    // ...
    assert_eq!(start.elapsed(), Duration::from_millis(100));
}
```

With the clock paused, Tokio moves time forward to the next timer whenever every task is waiting. Tests about timing become exact and finish in milliseconds. It needs the `test-util` feature.

## Coming from Go

Most of Go's concurrency vocabulary has a Tokio counterpart: goroutines are tasks, channels live in `tokio::sync`, `select` is `tokio::select!`, a `sync.WaitGroup` is a `JoinSet`, and cancelling a `context.Context` is cancelling a `CancellationToken` or dropping a future. The differences are where the learning is: Tokio schedules cooperatively, so blocking code holds up other tasks; channels close when the last sender is dropped rather than with `close`; and a task can be cancelled from outside. Every challenge's `learning.md` has a "Coming from Go" section on the parts it covers.

## Resources

- [The Tokio tutorial](https://tokio.rs/tokio/tutorial)
- [Tokio's API documentation](https://docs.rs/tokio)
- [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/), the Async Book
- [Unit Testing](https://tokio.rs/tokio/topics/testing), in the Tokio documentation, on testing with paused time
