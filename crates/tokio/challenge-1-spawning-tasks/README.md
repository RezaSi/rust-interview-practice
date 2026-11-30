[View the Scoreboard](SCOREBOARD.md)

# Tokio Challenge 1: Spawning Tasks

An async function doesn't run until something awaits it, and awaiting several in a row runs them one after another. To do things at the same time, you hand them to the runtime as tasks with `tokio::spawn`. This challenge covers the four things you'll do with tasks most often: start a batch and collect the results, race a few and cancel the losers, move blocking work off the runtime, and keep one panicking task from taking the rest down.

## Challenge Requirements

- **`fetch_all`** starts one task per URL, all at once, and returns every result, successes and failures alike, in the order of `urls`. Three fetches that take 300, 100 and 200 ms finish after 300 ms, not 600.
- **`fetch_first`** starts every fetch and returns the body of the first one that succeeds, as soon as it does; failures don't count. The fetches still running are cancelled. If every fetch fails, or there are none, it returns `None`, once the last one has failed.
- **`run_blocking`** runs jobs that block their thread, such as heavy computation or synchronous file I/O, all at the same time, on threads where they can't stall the async runtime. The results come back in input order.
- **`run_isolated`** runs each job as a task of its own. A job that panics becomes `Err` with its panic message, whether that was a literal (`panic!("boom")`) or formatted (`panic!("job {id} failed")`), and the other jobs carry on. The results come back in input order.

## Types and Function Signatures

The starter code provides:

```rust
pub struct FetchError {
    pub url: String,
    pub reason: String,
}

pub trait Fetcher: Send + Sync + 'static {
    fn fetch(&self, url: &str) -> impl Future<Output = Result<String, FetchError>> + Send;
}

pub type BlockingJob<T> = Box<dyn FnOnce() -> T + Send>;
pub type Job<T> = Pin<Box<dyn Future<Output = T> + Send>>;
```

You implement:

```rust
pub async fn fetch_all<F: Fetcher>(fetcher: Arc<F>, urls: Vec<String>) -> Vec<Result<String, FetchError>>
pub async fn fetch_first<F: Fetcher>(fetcher: Arc<F>, urls: Vec<String>) -> Option<String>
pub async fn run_blocking<T: Send + 'static>(jobs: Vec<BlockingJob<T>>) -> Vec<T>
pub async fn run_isolated<T: Send + 'static>(jobs: Vec<Job<T>>) -> Vec<Result<T, String>>
```

## Sample Usage

```rust
let fetcher = Arc::new(MyFetcher::new());

let pages = fetch_all(Arc::clone(&fetcher), vec!["/a".into(), "/b".into()]).await;

let fastest = fetch_first(fetcher, vec!["https://mirror-1".into(), "https://mirror-2".into()]).await;

let sums = run_blocking(vec![Box::new(move || checksum(&data)) as BlockingJob<u64>]).await;

let outcomes = run_isolated(vec![Box::pin(async { risky().await }) as Job<u32>]).await;
```

## Testing Requirements

Your solution must pass tests for:

- `fetch_all` running every fetch at the same time, and returning the results in input order with the errors kept
- `fetch_first` returning the first success as soon as it arrives, cancelling the fetches still running, and returning `None` once everything has failed
- `run_blocking` leaving the runtime free for other tasks while the jobs run, and returning the results in input order
- `run_isolated` turning panics into `Err` with the panic message, and running the jobs at the same time

Most tests run with Tokio's clock paused. `tokio::time::sleep` doesn't really wait: whenever every task is waiting, the clock jumps straight to the next timer. That lets the tests check exact timings, like "three fetches finish after exactly 300 ms", and still run in milliseconds. The fake fetcher in the tests also counts fetches that were dropped before they finished, which is what happens to a cancelled task.

Each test runs on a thread of its own and fails after 10 seconds if it's still going, so a loop that never awaits fails its test instead of hanging the whole run.

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/tokio/challenge-1-spawning-tasks` from the repository root. It copies the starter code to `crates/tokio/challenge-1-spawning-tasks/submissions/<your-username>/solution.rs`.
- **Implement** the four functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/tokio/challenge-1-spawning-tasks/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles Tokio, which takes a minute. Later runs only recompile your code.
