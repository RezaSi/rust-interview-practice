# Learning Materials for Graceful Shutdown

## Three Parts of a Shutdown

Tokio's guide to graceful shutdown splits it into three parts, and most servers follow them:

1. Notice that it's time to stop: a signal from the operating system, an admin endpoint, a fatal error somewhere.
2. Tell every part of the program to stop.
3. Wait for those parts to finish, up to a limit.

The rest of this page goes through the Tokio tools for each part.

## Noticing When to Stop

On a terminal, Ctrl-C sends SIGINT. Process managers and orchestrators send SIGTERM, then wait a while and kill the process if it's still running; Kubernetes waits 30 seconds by default. Tokio exposes both with the `signal` feature:

```rust
tokio::signal::ctrl_c().await?;

// Unix only
use tokio::signal::unix::{SignalKind, signal};
signal(SignalKind::terminate())?.recv().await;
```

Taking "when to stop" as a future parameter, as `serve` does here, keeps the server independent of where the request to stop comes from. Tests pass a timer, `main` passes the signal handler, and axum's `with_graceful_shutdown` takes a future for the same reason.

## Telling Tasks to Stop

`CancellationToken`, from the `tokio-util` crate, is a flag that tasks can wait on:

```rust
use tokio_util::sync::CancellationToken;

let token = CancellationToken::new();
let worker_token = token.clone();
let worker = tokio::spawn(async move {
    loop {
        tokio::select! {
            () = worker_token.cancelled() => break,
            job = next_job() => process(job).await,
        }
    }
    flush_buffers().await;
});

// later, anywhere:
token.cancel();
worker.await?;
```

- Clones share one state: cancelling any clone cancels them all.
- `cancelled()` completes immediately if the token is already cancelled, so a task that starts late still sees it.
- `is_cancelled()` checks without waiting.
- `child_token()` makes a token that's cancelled along with its parent but can also be cancelled alone, which is useful for stopping one part of a program without the rest.

The same can be built from a `watch` channel, and older code often does, but the token is harder to get wrong.

Cancelling a token doesn't stop anything by itself. Each task decides what to do when it sees it: finish the request it's on, flush a buffer, send a goodbye message. A task that never looks at the token runs until it's done or aborted.

## Waiting for Tasks

A `JoinSet` holds a group of tasks:

```rust
let mut set = JoinSet::new();
set.spawn(work(1));
set.spawn(work(2));
while let Some(result) = set.join_next().await {
    // result: Result<T, JoinError>
}
```

It returns results in the order tasks finish, `len()` says how many tasks it holds, `abort_all()` aborts them, and dropping the set aborts whatever is still in it.

A finished task's result stays in the set until it's joined. In a loop that runs for days, call `join_next` as tasks finish, or memory grows with every task ever spawned.

When you only need to wait and don't care about results, `TaskTracker` from `tokio-util` is lighter: it forgets each task as soon as it ends, and `tracker.close()` followed by `tracker.wait().await` waits for all of them. It can't abort tasks, though.

## Aborting Tasks

`JoinHandle::abort`, `AbortHandle::abort` and `JoinSet::abort_all` cancel tasks the same way dropping a future cancels it: the task stops at the next `.await` that isn't ready, and everything it owned is dropped. Joining an aborted task gives `Err(error)` with `error.is_cancelled()` true; a task that panicked gives one with `error.is_panic()` true.

Two kinds of task can't be stopped this way. One that never reaches an `.await`, such as a busy loop or a blocking call, keeps its thread until it finishes on its own. And a closure running in `spawn_blocking` runs to the end once it has started; aborting it has no effect.

## Putting a Limit on the Wait

`tokio::time::timeout` turns "wait for everything" into "wait for everything, but at most this long":

```rust
let all_done = async {
    while set.join_next().await.is_some() {}
};
if tokio::time::timeout(Duration::from_secs(30), all_done).await.is_err() {
    set.abort_all();
}
```

The grace period should start when the shutdown starts. A deadline computed when the server started would usually have passed long ago.

## Limiting Concurrency

A server that accepts every connection right away can be overwhelmed: each connection costs memory, file descriptors and work. The usual fix is a fixed number of slots. With a `JoinSet`, its `len()` already counts the tasks running, as long as finished ones are joined promptly. Another common way is a `Semaphore`, with the permit moved into the task so the slot frees itself when the task ends:

```rust
let slots = Arc::new(Semaphore::new(100));
loop {
    let permit = Arc::clone(&slots).acquire_owned().await?;
    let (socket, _) = listener.accept().await?;
    tokio::spawn(async move {
        handle(socket).await;
        drop(permit);
    });
}
```

Waiting for a slot before accepting means that at the limit, new connections queue up outside the server, in the operating system's backlog, just as connections wait in the channel in this challenge.

## Coming from Go

- **Shutting down a server.** Go's `http.Server.Shutdown(ctx)` closes the listeners, then waits for active connections to finish, until `ctx` expires. When it does, `Shutdown` returns an error and the handlers keep running; `Close` closes their connections, but Go has no way to stop a goroutine from outside. A Tokio task can be aborted at its next `.await`, so the server really does get back what the handler held.
- **Telling handlers.** In Go, handlers learn about shutdown through a `context.Context` that you cancel; every context derived from it sees `Done()` close. A `CancellationToken` plays that part, and `child_token()` is the counterpart of `context.WithCancel(parent)`.
- **Waiting.** A `sync.WaitGroup` with `Add`, `Done` and `Wait` becomes a `JoinSet` or a `TaskTracker`. Neither can be misused the way a WaitGroup can, by calling `Done` too often or `Add` after `Wait` has started.
- **Limiting concurrency.** The Go idiom of a buffered channel used as a semaphore, `slots := make(chan struct{}, 100)`, maps to `tokio::sync::Semaphore`.
- **Panics.** `net/http` recovers a panic in a handler and closes that connection, but a panic in any other goroutine crashes the whole process. In Tokio, a panic in any task ends only that task, and its `JoinHandle` reports it.

## Further Reading

- [Graceful Shutdown](https://tokio.rs/tokio/topics/shutdown), in the Tokio documentation
- [`tokio_util::sync::CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html)
- [`tokio::task::JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html) and [`tokio_util::task::TaskTracker`](https://docs.rs/tokio-util/latest/tokio_util/task/task_tracker/struct.TaskTracker.html)
- [mini-redis's server](https://github.com/tokio-rs/mini-redis/blob/master/src/server.rs), a small, well-commented Tokio server with a connection limit and graceful shutdown
