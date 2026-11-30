[View the Scoreboard](SCOREBOARD.md)

# Tokio Challenge 4: Graceful Shutdown

A server that stops by exiting cuts off whatever it was in the middle of: requests half-served, uploads half-written. Stopping well takes three steps: stop taking new work, tell the work in progress to finish, and wait for it, but not forever. In this challenge you'll write the loop at the heart of most Tokio servers, with a limit on how many connections it serves at once, and then its shutdown.

## Challenge Requirements

`serve` runs until `signal` completes or `connections` closes, whichever happens first.

- **Serving.** Each connection taken from `connections` is served by `handler.handle(connection, token)` in a task of its own, so one slow connection doesn't hold up the others. At most `config.max_concurrent` handlers run at once. While that many are running, new connections wait in the channel and are taken as handlers finish.
- **Panics.** A handler that panics doesn't stop the server. Its slot is freed and it counts as failed.
- **Shutting down.** When the signal completes or the channel closes, `serve` shuts down in four steps:
  1. It stops accepting connections. It closes the channel, so clients can't queue more, and the connections still waiting in it are never served.
  2. It cancels the `CancellationToken` every handler was given, so handlers that watch it can wrap up early.
  3. It waits for the handlers still running, for at most `config.grace` from the moment shutdown started.
  4. It aborts the handlers still running after that.
- **Returning.** `serve` returns as soon as every handler has ended, which can be long before the grace period is over. Its `ShutdownReport` counts how the handlers of all accepted connections ended: `completed` (returned, whether before or during the shutdown), `failed` (panicked) and `aborted`.

## Types and Function Signatures

```rust
pub struct Connection {
    pub id: u32,
}

pub trait Handler: Send + Sync + 'static {
    fn handle(
        &self,
        connection: Connection,
        shutdown: CancellationToken,
    ) -> impl Future<Output = ()> + Send;
}

pub struct ServerConfig {
    pub max_concurrent: usize,
    pub grace: Duration,
}

pub struct ShutdownReport {
    pub completed: usize,
    pub failed: usize,
    pub aborted: usize,
}

pub async fn serve<H: Handler>(
    handler: Arc<H>,
    connections: mpsc::Receiver<Connection>,
    signal: impl Future<Output = ()>,
    config: ServerConfig,
) -> ShutdownReport;
```

`CancellationToken` comes from the `tokio-util` crate, which the challenge already depends on. `max_concurrent` is at least 1.

## Sample Usage

A handler that wraps up early when the server shuts down:

```rust
struct Echo;

impl Handler for Echo {
    fn handle(
        &self,
        connection: Connection,
        shutdown: CancellationToken,
    ) -> impl Future<Output = ()> + Send {
        async move {
            let id = connection.id;
            tokio::select! {
                () = echo(connection) => {}
                () = shutdown.cancelled() => say_goodbye(id).await,
            }
        }
    }
}
```

And a server that runs until Ctrl-C:

```rust
let (connections_tx, connections_rx) = mpsc::channel(128);
tokio::spawn(accept_connections(listener, connections_tx));

let config = ServerConfig {
    max_concurrent: 1_000,
    grace: Duration::from_secs(30),
};
let ctrl_c = async {
    let _ = tokio::signal::ctrl_c().await;
};
let report = serve(Arc::new(Echo), connections_rx, ctrl_c, config).await;
println!(
    "{} completed, {} failed, {} aborted",
    report.completed, report.failed, report.aborted
);
```

## Testing Requirements

Your solution must pass tests for:

- handlers running at the same time, never more than `max_concurrent`, with waiting connections taken as slots free up
- a panicking handler counting as failed, freeing its slot, and leaving the server running
- `serve` waiting for the handlers still running after the signal, and returning as soon as the last one ends
- every handler's token being cancelled when shutdown starts, and not before
- handlers still running at the end of the grace period being aborted, with the grace period counted from the start of the shutdown, a grace period of zero included
- no connection being served once shutdown has started, whether it arrives later or was waiting for a slot, and the channel being closed
- the signal being noticed even while every slot is taken
- shutdown starting when the channel closes
- a busy server with hundreds of connections accounting for every one of them

The tests run on Tokio's paused clock, so they check exact timings, like a handler being aborted at 600 ms, without waiting in real time. Their fake handler records when each connection started and how its handler ended; a handler whose future was dropped before it finished counts as aborted. A call that never finishes fails its test with a message saying what never finished, and each test fails after 10 seconds if it's still running, so a loop that never awaits can't hang the whole run.

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/tokio/challenge-4-graceful-shutdown` from the repository root. It copies the starter code to `crates/tokio/challenge-4-graceful-shutdown/submissions/<your-username>/solution.rs`.
- **Implement** `serve`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/tokio/challenge-4-graceful-shutdown/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles Tokio, which takes a minute. Later runs only recompile your code.
