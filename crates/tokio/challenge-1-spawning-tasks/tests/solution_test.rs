use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};
use tokio::time::Instant;
use tokio_challenge_1::{
    BlockingJob, FetchError, Fetcher, Job, fetch_all, fetch_first, run_blocking, run_isolated,
};

/// A fetcher that takes a set amount of time per URL, then returns a set
/// result. It counts fetches that finished and fetches that were dropped
/// before they could finish, which is what happens to a cancelled task.
#[derive(Default)]
struct FakeFetcher {
    responses: HashMap<String, (u64, Result<String, String>)>,
    finished: Arc<AtomicUsize>,
    cancelled: Arc<AtomicUsize>,
}

impl FakeFetcher {
    fn new(responses: &[(&str, u64, Result<&str, &str>)]) -> Arc<Self> {
        let responses = responses
            .iter()
            .map(|&(url, millis, result)| {
                let result = result.map(String::from).map_err(String::from);
                (url.to_string(), (millis, result))
            })
            .collect();
        Arc::new(Self {
            responses,
            ..Self::default()
        })
    }

    fn finished(&self) -> usize {
        self.finished.load(Ordering::SeqCst)
    }

    fn cancelled(&self) -> usize {
        self.cancelled.load(Ordering::SeqCst)
    }
}

/// Counts a fetch as cancelled if it's dropped before it finished.
struct InFlight {
    done: bool,
    cancelled: Arc<AtomicUsize>,
}

impl Drop for InFlight {
    fn drop(&mut self) {
        if !self.done {
            self.cancelled.fetch_add(1, Ordering::SeqCst);
        }
    }
}

impl Fetcher for FakeFetcher {
    fn fetch(&self, url: &str) -> impl Future<Output = Result<String, FetchError>> + Send {
        let url = url.to_string();
        let (millis, result) = self
            .responses
            .get(&url)
            .cloned()
            .unwrap_or((0, Err(String::from("unknown URL"))));
        let finished = Arc::clone(&self.finished);
        let cancelled = Arc::clone(&self.cancelled);
        async move {
            let mut in_flight = InFlight {
                done: false,
                cancelled,
            };
            tokio::time::sleep(Duration::from_millis(millis)).await;
            in_flight.done = true;
            finished.fetch_add(1, Ordering::SeqCst);
            result.map_err(|reason| FetchError { url, reason })
        }
    }
}

fn urls(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// A single-threaded runtime with Tokio's clock paused: sleeps and timeouts
/// don't wait in real time, the clock jumps to the next timer whenever every
/// task is waiting.
fn paused() -> Runtime {
    Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .expect("a runtime")
}

/// A single-threaded runtime on the real clock.
fn real_time() -> Runtime {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
}

/// Runs an async test on a runtime of its own, on a thread of its own, and
/// fails it if it's still running after 10 real seconds. Code that loops
/// without ever awaiting can't be stopped by a timeout inside the runtime, so
/// without this it would hang the whole test run.
fn run_test(runtime: fn() -> Runtime, test: impl Future<Output = ()> + Send + 'static) {
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || {
        runtime().block_on(test);
        let _ = done_tx.send(());
    });
    match done_rx.recv_timeout(Duration::from_secs(10)) {
        Ok(()) => {}
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the test failed; the reason is printed above")
        }
        Err(RecvTimeoutError::Timeout) => {
            panic!(
                "the test was still running after 10 seconds; is something looping without awaiting?"
            )
        }
    }
}

/// Gives the runtime a moment to finish cancelling aborted tasks.
async fn settle() {
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
}

#[test]
fn fetch_all_runs_the_fetches_at_the_same_time() {
    run_test(paused, async {
        let fetcher = FakeFetcher::new(&[
            ("a", 300, Ok("A")),
            ("b", 100, Ok("B")),
            ("c", 200, Ok("C")),
        ]);
        let start = Instant::now();
        let results = fetch_all(fetcher, urls(&["a", "b", "c"])).await;
        assert_eq!(
            start.elapsed(),
            ms(300),
            "at the same time, three fetches take as long as the slowest one, not 600 ms"
        );
        assert_eq!(
            results,
            [
                Ok(String::from("A")),
                Ok(String::from("B")),
                Ok(String::from("C"))
            ]
        );
    });
}

#[test]
fn fetch_all_keeps_the_input_order_and_the_errors() {
    run_test(paused, async {
        let fetcher = FakeFetcher::new(&[
            ("slow", 50, Ok("S")),
            ("down", 10, Err("503")),
            ("fast", 1, Ok("F")),
        ]);
        let results = fetch_all(fetcher, urls(&["slow", "down", "fast"])).await;
        assert_eq!(
            results,
            [
                Ok(String::from("S")),
                Err(FetchError {
                    url: String::from("down"),
                    reason: String::from("503")
                }),
                Ok(String::from("F")),
            ]
        );
        assert!(
            fetch_all(FakeFetcher::new(&[]), Vec::new())
                .await
                .is_empty()
        );
    });
}

#[test]
fn fetch_first_returns_the_first_success() {
    run_test(paused, async {
        let fetcher = FakeFetcher::new(&[
            ("a", 300, Ok("A")),
            ("b", 100, Err("404")),
            ("c", 200, Ok("C")),
        ]);
        let start = Instant::now();
        let first = fetch_first(Arc::clone(&fetcher), urls(&["a", "b", "c"])).await;
        assert_eq!(first.as_deref(), Some("C"));
        assert_eq!(
            start.elapsed(),
            ms(200),
            "c succeeds after 200 ms; b's failure at 100 ms doesn't count"
        );
    });
}

#[test]
fn fetch_first_cancels_the_other_fetches() {
    run_test(paused, async {
        let fetcher = FakeFetcher::new(&[
            ("a", 300, Ok("A")),
            ("b", 100, Ok("B")),
            ("c", 500, Ok("C")),
        ]);
        let first = fetch_first(Arc::clone(&fetcher), urls(&["a", "b", "c"])).await;
        assert_eq!(first.as_deref(), Some("B"));
        settle().await;
        assert_eq!(fetcher.cancelled(), 2, "a and c should have been cancelled");
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(fetcher.finished(), 1, "only b should ever finish");
    });
}

#[test]
fn fetch_first_returns_none_when_everything_fails() {
    run_test(paused, async {
        let fetcher = FakeFetcher::new(&[("a", 30, Err("500")), ("b", 10, Err("404"))]);
        let start = Instant::now();
        assert_eq!(fetch_first(fetcher, urls(&["a", "b"])).await, None);
        assert_eq!(
            start.elapsed(),
            ms(30),
            "it has to wait for the last failure"
        );
        assert_eq!(fetch_first(FakeFetcher::new(&[]), Vec::new()).await, None);
    });
}

#[test]
fn run_blocking_keeps_the_runtime_free() {
    run_test(real_time, async {
        // Eight jobs that each block their thread for 100 ms. On their own
        // threads they finish together in about 100 ms; on the runtime's single
        // thread they'd take 800 ms, one after another.
        let jobs: Vec<BlockingJob<usize>> = (0..8_usize)
            .map(|i| {
                Box::new(move || {
                    std::thread::sleep(ms(100));
                    i * 10
                }) as BlockingJob<usize>
            })
            .collect();
        let start = std::time::Instant::now();
        let results = run_blocking(jobs).await;
        let elapsed = start.elapsed();
        assert_eq!(results, [0, 10, 20, 30, 40, 50, 60, 70]);
        assert!(
            elapsed < ms(400),
            "eight 100 ms jobs took {elapsed:?}; they should run on threads of their own, at the same time"
        );
    });
}

#[test]
fn run_blocking_returns_results_in_order() {
    run_test(real_time, async {
        let jobs: Vec<BlockingJob<String>> = [30, 0, 15]
            .into_iter()
            .map(|millis| {
                Box::new(move || {
                    std::thread::sleep(ms(millis));
                    format!("slept {millis}")
                }) as BlockingJob<String>
            })
            .collect();
        assert_eq!(
            run_blocking(jobs).await,
            ["slept 30", "slept 0", "slept 15"]
        );
        assert!(run_blocking::<u8>(Vec::new()).await.is_empty());
    });
}

#[test]
fn run_isolated_survives_panics() {
    run_test(real_time, async {
        let jobs: Vec<Job<u32>> = vec![
            Box::pin(async { 1 }),
            Box::pin(async { panic!("job two failed") }),
            Box::pin(async { 3 }),
            Box::pin(async {
                let id = 4;
                panic!("job {id} failed too")
            }),
        ];
        assert_eq!(
            run_isolated(jobs).await,
            [
                Ok(1),
                Err(String::from("job two failed")),
                Ok(3),
                Err(String::from("job 4 failed too")),
            ]
        );
    });
}

#[test]
fn run_isolated_runs_the_jobs_at_the_same_time() {
    run_test(paused, async {
        let jobs: Vec<Job<&str>> = vec![
            Box::pin(async {
                tokio::time::sleep(ms(200)).await;
                "slow"
            }),
            Box::pin(async {
                tokio::time::sleep(ms(100)).await;
                "fast"
            }),
        ];
        let start = Instant::now();
        assert_eq!(run_isolated(jobs).await, [Ok("slow"), Ok("fast")]);
        assert_eq!(start.elapsed(), ms(200));
    });
}
