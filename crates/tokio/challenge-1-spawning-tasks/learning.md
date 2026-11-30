# Learning Materials for Spawning Tasks

## Futures Are Lazy

Calling an async function doesn't run it. It returns a future, a value that describes the work, and nothing happens until something polls it, usually by `.await`ing it:

```rust
let a = fetch("a"); // nothing has happened yet
let b = fetch("b");
let a = a.await;    // runs a to completion
let b = b.await;    // only now does b start
```

Awaiting one future after another runs them one after another, even in async code. To run them at the same time, they have to be given to the runtime as separate tasks.

## Tasks

```rust
let handle: JoinHandle<String> = tokio::spawn(async move { fetcher.fetch(&url).await });
// ... the task is already running ...
let body = handle.await?;
```

`tokio::spawn` hands a future to the runtime, which runs it alongside every other task. Tokio's default runtime spreads tasks over a thread per CPU core, so tasks can also run in parallel. The `JoinHandle` it returns is a future that completes with the task's output.

Two bounds on `spawn` explain most compiler errors around it:

- **`'static`:** a task can outlive the function that spawned it, so it can't hold references into that function's variables. Move owned data into the task, and share with `Arc` when several tasks need the same thing.
- **`Send`:** a task can move between threads while it's suspended at an `.await`, so everything it holds across an `.await` must be `Send`. An `Rc`, or a `MutexGuard` from `std::sync::Mutex`, held across an await is the usual culprit.

Dropping a `JoinHandle` does not stop its task; the task keeps running, detached. `handle.abort()` cancels it.

## `JoinSet`

When you need results in the order tasks finish, or want to cancel a whole group together, use a `JoinSet`:

```rust
let mut set = JoinSet::new();
for url in urls {
    let fetcher = Arc::clone(&fetcher);
    set.spawn(async move { fetcher.fetch(&url).await });
}
while let Some(result) = set.join_next().await {
    // result: Result<Result<String, FetchError>, JoinError>
}
```

Dropping a `JoinSet` aborts every task still in it, which makes "first success wins, cancel the rest" a plain `return`.

## What Cancelling Means

Aborting a task doesn't interrupt it in the middle of whatever it's doing. The task stops the next time it reaches an `.await` that isn't ready, and its future is dropped there, running the destructors of everything it held. This is cooperative: a task in a long computation that never awaits can't be cancelled until it does. The fake fetcher in the tests uses exactly this: a value that counts as "cancelled" if it's dropped before the fetch finishes.

## Don't Block the Runtime

Tokio runs many tasks on a few threads, switching between them at each `.await`. Code that blocks a thread, such as `std::thread::sleep`, a long computation or a synchronous file read, holds that thread and every task waiting to run on it. With the single-threaded runtime that `#[tokio::test]` uses by default, one blocking call stops everything.

`tokio::task::spawn_blocking` moves such work to a separate pool of threads made for it:

```rust
let digest = tokio::task::spawn_blocking(move || sha256(&big_file)).await?;
```

For CPU-heavy work that parallelizes well, the `rayon` crate is often a better fit, called from inside `spawn_blocking`.

## Panics in Tasks

A panic inside a task ends that task, not the program. Its `JoinHandle` reports it as a `JoinError`:

```rust
match handle.await {
    Ok(value) => { /* ... */ }
    Err(error) if error.is_panic() => {
        let payload = error.into_panic(); // Box<dyn Any + Send>
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned());
    }
    Err(error) => { /* the task was cancelled */ }
}
```

A literal `panic!("boom")` carries a `&'static str`; a formatted `panic!("job {id} failed")` carries a `String`.

## Testing With Paused Time

```rust
#[tokio::test(start_paused = true)]
async fn finishes_in_300_ms() {
    let start = tokio::time::Instant::now();
    // ...
    assert_eq!(start.elapsed(), Duration::from_millis(300));
}
```

With the clock paused, `tokio::time::sleep` and timeouts don't wait in real time: when every task is waiting, the runtime moves the clock straight to the next timer. Tests about timing become exact and fast. It needs the `test-util` feature, and it only affects Tokio's clock (`tokio::time::Instant`), not `std::time::Instant` or `std::thread::sleep`.

## Coming from Go

If you know Go's concurrency, the pieces map like this:

| Go | Tokio |
|----|-------|
| `go f()` | `tokio::spawn(async move { f().await })` |
| a `sync.WaitGroup` plus a results slice | a `Vec<JoinHandle<T>>`, awaited in order |
| `errgroup.Group` | `JoinSet` |
| `ctx.Done()` to stop a goroutine | `handle.abort()`, or dropping the `JoinSet` |
| a blocking call in a goroutine | `spawn_blocking`; never block in a task |

The biggest difference is scheduling. Go's runtime preempts goroutines and moves goroutines stuck in blocking system calls out of the way, so blocking code in a goroutine is mostly fine. Tokio is cooperative: a task only gives up its thread at an `.await`, so blocking code in a task blocks other tasks too. The other difference is panics: an unrecovered panic in any goroutine crashes the whole Go program, while a panic in a Tokio task only ends that task.

## Further Reading

- [The Tokio tutorial: Spawning](https://tokio.rs/tokio/tutorial/spawning)
- [`tokio::task::JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html) and [`tokio::task::spawn_blocking`](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html)
- [Async: What is blocking?](https://ryhl.io/blog/async-what-is-blocking/), Alice Ryhl
- [`tokio::time::pause`](https://docs.rs/tokio/latest/tokio/time/fn.pause.html)
