[View the Scoreboard](SCOREBOARD.md)

# Tokio Challenge 3: Timeouts and Select

Anything that talks over a network needs a plan for when the other side is slow. In this challenge you'll put a time limit on a future, retry a flaky operation with backoff, send a backup request when the first one is slow, and group a stream of items into batches by size and by time. The last two use `tokio::select!`, which waits on several futures at once and acts on whichever finishes first.

## Challenge Requirements

- **`with_timeout`** runs `work` for at most `limit`. If the work finishes in time, its output comes back as `Ok` right away. If not, the work is cancelled at the limit and the result is `Err(TimedOut)`.
- **`retry`** calls `operation` until an attempt succeeds or `policy.attempts` attempts have failed, and returns the first success or the last failure.
  - Each call gets the attempt's number, starting at 1.
  - An attempt that returns an error fails with `RetryError::Failed(error)`. One that takes longer than `policy.attempt_timeout` is cancelled and fails with `RetryError::TimedOut`.
  - After a failed attempt, `retry` waits before the next one: `initial_backoff` the first time, then twice the previous wait, but never more than `max_backoff`. There's no wait after the last attempt.
  - With an initial backoff of 100 ms and a maximum of 250 ms, six attempts that fail right away start at 0, 100, 300, 550, 800 and 1,050 ms.
- **`hedged`** starts `primary`. If it hasn't finished after `delay`, it starts `backup` as well and returns whichever of the two finishes first, cancelling the other. If `primary` finishes within `delay`, `backup` never runs.
- **`batch`** reads `items` and sends them on to `batches` in groups, in order.
  - A batch goes out as soon as it has `max_size` items, or `max_wait` after its first item arrived, whichever comes first. With a `max_wait` of 100 ms, items that arrive at 0 and 30 ms go out together at 100 ms, and items that arrive at 150 and 180 ms go out at 250 ms.
  - When `items` closes, what's left goes out right away as a last batch, and `batch` returns.
  - If nobody is receiving batches any more, `batch` returns instead of sending.
  - Batches are never empty.

## Types and Function Signatures

```rust
pub struct TimedOut;

pub struct RetryPolicy {
    pub attempts: u32,
    pub attempt_timeout: Duration,
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
}

pub enum RetryError<E> {
    Failed(E),
    TimedOut,
}

pub async fn with_timeout<T>(limit: Duration, work: impl Future<Output = T>) -> Result<T, TimedOut>;

pub async fn retry<T, E, F, Fut>(policy: RetryPolicy, operation: F) -> Result<T, RetryError<E>>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>;

pub async fn hedged<T>(
    primary: impl Future<Output = T>,
    backup: impl Future<Output = T>,
    delay: Duration,
) -> T;

pub async fn batch<T>(
    items: mpsc::Receiver<T>,
    batches: mpsc::Sender<Vec<T>>,
    max_size: usize,
    max_wait: Duration,
);
```

`policy.attempts` and `max_size` are at least 1.

## Sample Usage

```rust
match with_timeout(Duration::from_secs(2), fetch(url)).await {
    Ok(page) => render(page),
    Err(TimedOut) => show_error("the server took too long"),
}

let policy = RetryPolicy {
    attempts: 5,
    attempt_timeout: Duration::from_secs(2),
    initial_backoff: Duration::from_millis(100),
    max_backoff: Duration::from_secs(2),
};
let rates = retry(policy, |_attempt| fetch_rates(&client)).await;

let price = hedged(quote(&primary), quote(&replica), Duration::from_millis(50)).await;

let (items_tx, items_rx) = mpsc::channel(1024);
let (batches_tx, mut batches_rx) = mpsc::channel(16);
tokio::spawn(batch(items_rx, batches_tx, 500, Duration::from_millis(200)));
while let Some(rows) = batches_rx.recv().await {
    database.insert_many(rows).await;
}
```

## Testing Requirements

Your solution must pass tests for:

- `with_timeout` returning the work's output as soon as it's ready, and giving up at the limit and cancelling the work
- `retry` returning the first success, the last failure, and `TimedOut` for an attempt that took too long
- `retry` starting every attempt exactly on schedule: doubling waits up to `max_backoff`, no wait after the last attempt, and no overflow over a hundred attempts
- `hedged` not starting the backup when the primary is quick, starting it after the delay, and letting the primary keep running once the backup has started
- `batch` sending full batches right away, timing each batch from its first item, sending what's left when the input closes, never sending an empty batch, keeping every item in order, and stopping when nobody receives batches

The tests run on Tokio's paused clock, so they check exact timings, like an attempt starting at 550 ms, without waiting in real time. They run `batch` as a task of its own with `tokio::spawn`, so its future has to be `Send`. A call that never finishes fails its test with a message saying what never finished, and each test fails after 10 seconds if it's still running, so a loop that never awaits can't hang the whole run.

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/tokio/challenge-3-timeouts-and-select` from the repository root. It copies the starter code to `crates/tokio/challenge-3-timeouts-and-select/submissions/<your-username>/solution.rs`.
- **Implement** `with_timeout`, `retry`, `hedged` and `batch`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/tokio/challenge-3-timeouts-and-select/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles Tokio, which takes a minute. Later runs only recompile your code.
