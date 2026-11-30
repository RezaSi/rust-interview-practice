# Hints for Spawning Tasks

## Hint 1: A Task Has to Own What It Uses
`tokio::spawn` needs a future that's `'static`: the task can outlive the function that started it, so it can't borrow anything from it. Clone the `Arc` and move the clone, and the URL, into an `async move` block:

```rust
let fetcher = Arc::clone(&fetcher);
let handle = tokio::spawn(async move { fetcher.fetch(&url).await });
```

## Hint 2: Start Everything, Then Wait
Spawning and immediately awaiting each task in a loop runs them one at a time. Collect the `JoinHandle`s into a `Vec` first, then await them in order. A task starts running the moment it's spawned, whether or not anyone awaits its handle yet.

## Hint 3: What a `JoinHandle` Gives Back
Awaiting a `JoinHandle<T>` gives `Result<T, JoinError>`. It's `Err` only when the task panicked or was cancelled, so for `fetch_all` the value inside is the fetch's own `Result`.

## Hint 4: Racing With `JoinSet`
`tokio::task::JoinSet` holds a group of tasks. `spawn` adds one, and `join_next().await` returns whichever finishes next, or `None` when they're all done. Return as soon as a fetch succeeds: when the `JoinSet` is dropped, every task still in it is aborted.

## Hint 5: Blocking Work
`tokio::task::spawn_blocking(job)` runs a closure on a separate pool of threads meant for blocking. A `Box<dyn FnOnce() -> T + Send>` is itself an `FnOnce`, so `jobs.into_iter().map(tokio::task::spawn_blocking)` starts them all.

## Hint 6: Panic Messages
`JoinError::try_into_panic` gives the panic's payload as a `Box<dyn Any + Send>`. A literal message is a `&'static str`, a formatted one a `String`, so try `downcast_ref::<&str>()` and then `downcast_ref::<String>()`.
