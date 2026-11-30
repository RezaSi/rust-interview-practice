# Learning Materials for Concurrent Web Content Aggregator

## Fan-Out, Fan-In

The pattern has three steps:

1. **Fan out:** split the work into independent jobs and hand them to workers.
2. **Work:** each worker processes jobs without coordinating with the others.
3. **Fan in:** collect the results in one place.

The easiest thing to get wrong is the order. Workers finish in whatever order the network allows, so if you append results as they arrive, the output order changes from run to run. Tag each job with its index and put each result back at that index:

```rust
let mut results: Vec<Option<Output>> = vec![None; jobs.len()];
for (index, output) in finished {
    results[index] = Some(output);
}
```

## A Worker Pool with Scoped Threads

A fixed pool is the usual way to bound concurrency: N threads, each taking the next job until there are none left. With `std::thread::scope` the workers can borrow everything they need, and a shared atomic counter replaces a job queue:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

let next = AtomicUsize::new(0);
std::thread::scope(|scope| {
    for _ in 0..workers {
        scope.spawn(|| {
            while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                handle(job);
            }
        });
    }
}); // every worker has finished here
```

`fetch_add` returns the old value and increments in one atomic step, so no two workers get the same index. Scoped threads can't leak: the scope doesn't return until they're done, which rules out the "forgot to wait for the goroutines" class of bug.

## Cooperative Cancellation

You can't kill a thread from the outside in Rust (or in Go, for that matter). Cancellation is cooperative: someone sets a flag, and the workers check it at safe points:

```rust
#[derive(Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

// in the worker loop
while !cancel.is_cancelled() {
    // claim and run the next job
}
```

Where you check matters. Checking before each job means a cancellation stops new work immediately, while a job already in progress runs to completion. If a single fetch could hang, the fetcher itself needs a timeout. HTTP clients like `reqwest` have one, and in async code you can wrap any future in `tokio::time::timeout`, which cancels it by dropping it. Challenge 30 builds a richer cancellation context, with deadlines and parent-child propagation.

## Errors Per Item

Returning `Vec<Result<Page, FetchError>>` keeps every failure next to the URL that caused it, and lets one broken site fail without affecting the rest. If you ever do want all-or-nothing, an iterator of `Result`s can be collected into a single `Result`:

```rust
let all: Result<Vec<Page>, FetchError> = results.into_iter().collect();
// Ok(pages) if every item succeeded, otherwise the first error
```

## Parsing Without a Parser

`str::find` and slicing are enough for well-behaved input:

```rust
let start = html.find("<title>")? + "<title>".len();
let len = html[start..].find("</title>")?;
let title = &html[start..start + len];
```

The indexes `find` returns always fall on character boundaries, so these slices can't panic even with non-ASCII text. Real-world HTML is messier (attributes in any order, single quotes, uppercase tags, broken markup), and real crawlers use an actual parser such as [`scraper`](https://docs.rs/scraper).

## Threads or Async?

A pool of OS threads is perfect for a few dozen concurrent fetches. For thousands of open connections, threads get expensive and async I/O takes over: with tokio, the same aggregator is a `JoinSet` of tasks limited by a `Semaphore`, or a stream with `buffer_unordered(n)`. The structure (bounded concurrency, results by index, a cancellation signal) stays the same.

## Coming from Go

If you solved this challenge in the Go track:

- **`context.Context`:** Go's version threads a context through every call and checks `ctx.Done()`. The `CancelToken` here is the cancellation half of that, written by hand. In async Rust, `tokio_util::sync::CancellationToken` does the same job.
- **`sync.WaitGroup`:** `thread::scope` waits for all workers automatically, and you can't forget to call `Done`.
- **Goroutine leaks:** a goroutine blocked forever on a channel nobody reads is a common Go bug. Scoped threads can't outlive their scope, so the equivalent leak can't happen here.
- **Results by index:** the idiomatic Go fix for ordering is the same: `results[i] = r` into a pre-sized slice instead of `append`.
- **Cost:** spawning a goroutine per URL is normal in Go. One OS thread per URL isn't, which is why the worker limit is part of the requirements.

## Further Reading

- [The Rust Book: Using Threads to Run Code Simultaneously](https://doc.rust-lang.org/book/ch16-01-threads.html)
- [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html)
- [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html)
- [`Iterator::collect` into a `Result`](https://doc.rust-lang.org/std/result/enum.Result.html#impl-FromIterator%3CResult%3CA,+E%3E%3E-for-Result%3CV,+E%3E)
- [Tokio tutorial: Spawning](https://tokio.rs/tokio/tutorial/spawning), for the async version of the same idea
