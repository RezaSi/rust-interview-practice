use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep, sleep_until};
use tokio_challenge_3::{RetryError, RetryPolicy, TimedOut, batch, hedged, retry, with_timeout};

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).expect("a short duration")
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

/// Runs an async test on a runtime of its own, on a thread of its own, and
/// fails it if it's still running after 10 real seconds. Code that loops
/// without ever awaiting can't be stopped by a timeout inside the runtime, so
/// without this it would hang the whole test run.
fn run_test(runtime: fn() -> Runtime, test: impl Future<Output = ()> + Send + 'static) {
    let (done_tx, done_rx) = std::sync::mpsc::channel();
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

/// Fails the test, instead of hanging it, if `future` doesn't finish within
/// 5 seconds of Tokio time. With the clock paused, that's immediately whenever
/// nothing else can make progress.
async fn within<T>(what: &str, future: impl Future<Output = T>) -> T {
    match tokio::time::timeout(Duration::from_secs(5), future).await {
        Ok(value) => value,
        Err(_) => panic!("{what} never finished"),
    }
}

/// Records what happened to one piece of work: whether it started (was
/// polled at all), and whether it was dropped before it finished, which is
/// what cancelling a future does.
#[derive(Default)]
struct Probe {
    started: AtomicBool,
    finished: AtomicBool,
    cancelled: AtomicBool,
}

impl Probe {
    fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Work that takes `millis` and then returns `value`.
    fn work<T>(self: &Arc<Self>, millis: u64, value: T) -> impl Future<Output = T> + use<T> {
        let probe = Arc::clone(self);
        async move {
            probe.started.store(true, Ordering::SeqCst);
            let _watch = CancelWatch(Arc::clone(&probe));
            sleep(ms(millis)).await;
            probe.finished.store(true, Ordering::SeqCst);
            value
        }
    }

    fn started(&self) -> bool {
        self.started.load(Ordering::SeqCst)
    }

    fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

struct CancelWatch(Arc<Probe>);

impl Drop for CancelWatch {
    fn drop(&mut self) {
        if !self.0.finished.load(Ordering::SeqCst) {
            self.0.cancelled.store(true, Ordering::SeqCst);
        }
    }
}

// ---------------------------------------------------------------------------
// with_timeout
// ---------------------------------------------------------------------------

#[test]
fn with_timeout_returns_work_that_finishes_in_time() {
    run_test(paused, async {
        let probe = Probe::new();
        let start = Instant::now();
        let result = with_timeout(ms(100), probe.work(60, "done")).await;
        assert_eq!(result, Ok("done"));
        assert_eq!(
            start.elapsed(),
            ms(60),
            "it should return as soon as the work is done"
        );
    });
}

#[test]
fn with_timeout_gives_up_at_the_limit_and_cancels_the_work() {
    run_test(paused, async {
        let probe = Probe::new();
        let start = Instant::now();
        let result = with_timeout(ms(100), probe.work(5_000, "too late")).await;
        assert_eq!(result, Err(TimedOut));
        assert_eq!(start.elapsed(), ms(100));
        assert!(probe.cancelled(), "the work should be cancelled");
    });
}

// ---------------------------------------------------------------------------
// retry
// ---------------------------------------------------------------------------

fn policy(attempts: u32) -> RetryPolicy {
    RetryPolicy {
        attempts,
        attempt_timeout: ms(500),
        initial_backoff: ms(100),
        max_backoff: ms(1_000),
    }
}

/// What one attempt of a scripted operation does.
#[derive(Debug, Clone, Copy)]
enum Step {
    Fail,
    Succeed,
    /// Takes far longer than any attempt timeout.
    Hang,
}

type Attempt = Pin<Box<dyn Future<Output = Result<u32, String>> + Send>>;
type Log = Arc<Mutex<Vec<(u32, u64)>>>;

/// An operation for `retry` whose attempt `n` does `steps[n - 1]`, and a log
/// of (attempt number, milliseconds since the start) for every attempt that
/// started. A successful attempt returns its number.
fn scripted(steps: &[Step]) -> (impl FnMut(u32) -> Attempt + Send + use<>, Log) {
    let start = Instant::now();
    let steps = steps.to_vec();
    let log = Log::default();
    let record = Arc::clone(&log);
    let operation = move |attempt: u32| -> Attempt {
        let step = attempt
            .checked_sub(1)
            .and_then(|index| steps.get(index as usize))
            .copied()
            .unwrap_or(Step::Fail);
        let record = Arc::clone(&record);
        Box::pin(async move {
            record
                .lock()
                .unwrap()
                .push((attempt, millis(start.elapsed())));
            match step {
                Step::Fail => Err(format!("attempt {attempt} failed")),
                Step::Succeed => Ok(attempt),
                Step::Hang => {
                    sleep(Duration::from_secs(3_600)).await;
                    Ok(attempt)
                }
            }
        })
    };
    (operation, log)
}

fn attempts(log: &Log) -> Vec<(u32, u64)> {
    log.lock().unwrap().clone()
}

#[test]
fn retry_returns_the_first_success() {
    run_test(paused, async {
        let (operation, log) = scripted(&[Step::Fail, Step::Fail, Step::Succeed, Step::Succeed]);
        let result = within("retry", retry(policy(5), operation)).await;
        assert_eq!(result, Ok(3));
        assert_eq!(
            attempts(&log),
            [(1, 0), (2, 100), (3, 300)],
            "(attempt, started after ms)"
        );
    });
}

#[test]
fn retry_returns_the_last_error_when_every_attempt_fails() {
    run_test(paused, async {
        let (operation, log) = scripted(&[Step::Fail; 4]);
        let start = Instant::now();
        let result = within("retry", retry(policy(4), operation)).await;
        assert_eq!(
            result,
            Err(RetryError::Failed(String::from("attempt 4 failed")))
        );
        assert_eq!(
            attempts(&log),
            [(1, 0), (2, 100), (3, 300), (4, 700)],
            "(attempt, started after ms)"
        );
        assert_eq!(
            start.elapsed(),
            ms(700),
            "there's no wait after the last attempt"
        );
    });
}

#[test]
fn retry_waits_no_longer_than_max_backoff() {
    run_test(paused, async {
        let (operation, log) = scripted(&[Step::Fail; 6]);
        let policy = RetryPolicy {
            max_backoff: ms(250),
            ..policy(6)
        };
        let _ = within("retry", retry(policy, operation)).await;
        assert_eq!(
            attempts(&log),
            [(1, 0), (2, 100), (3, 300), (4, 550), (5, 800), (6, 1_050)],
            "(attempt, started after ms)"
        );
    });
}

#[test]
fn retry_counts_a_slow_attempt_as_failed() {
    run_test(paused, async {
        let (operation, log) = scripted(&[Step::Hang, Step::Succeed]);
        let result = within("retry", retry(policy(3), operation)).await;
        assert_eq!(result, Ok(2));
        // The first attempt is given up on after 500 ms, then retry waits 100 ms.
        assert_eq!(
            attempts(&log),
            [(1, 0), (2, 600)],
            "(attempt, started after ms)"
        );
    });
}

#[test]
fn retry_reports_a_timeout_on_the_last_attempt() {
    run_test(paused, async {
        let (operation, _log) = scripted(&[Step::Fail, Step::Hang]);
        let start = Instant::now();
        let result = within("retry", retry(policy(2), operation)).await;
        assert_eq!(result, Err(RetryError::TimedOut));
        assert_eq!(start.elapsed(), ms(600));
    });
}

#[test]
fn retry_with_a_single_attempt_does_not_wait() {
    run_test(paused, async {
        let (operation, log) = scripted(&[Step::Fail]);
        let start = Instant::now();
        let result = within("retry", retry(policy(1), operation)).await;
        assert_eq!(
            result,
            Err(RetryError::Failed(String::from("attempt 1 failed")))
        );
        assert_eq!(attempts(&log), [(1, 0)]);
        assert_eq!(start.elapsed(), Duration::ZERO);
    });
}

#[test]
fn retry_handles_long_sequences_without_overflow() {
    run_test(paused, async {
        let (operation, log) = scripted(&[Step::Fail; 100]);
        let policy = RetryPolicy {
            initial_backoff: ms(1),
            max_backoff: ms(5),
            ..policy(100)
        };
        let start = Instant::now();
        let result = within("retry", retry(policy, operation)).await;
        assert_eq!(
            result,
            Err(RetryError::Failed(String::from("attempt 100 failed")))
        );
        assert_eq!(attempts(&log).len(), 100);
        // Waits of 1, 2 and 4 ms, then 5 ms for each of the other 96.
        assert_eq!(start.elapsed(), ms(7 + 5 * 96));
    });
}

// ---------------------------------------------------------------------------
// hedged
// ---------------------------------------------------------------------------

#[test]
fn hedged_returns_a_quick_primary_without_starting_the_backup() {
    run_test(paused, async {
        let (primary, backup) = (Probe::new(), Probe::new());
        let start = Instant::now();
        let winner = within(
            "hedged",
            hedged(
                primary.work(60, "primary"),
                backup.work(10, "backup"),
                ms(100),
            ),
        )
        .await;
        assert_eq!(winner, "primary");
        assert_eq!(start.elapsed(), ms(60));
        assert!(
            !backup.started(),
            "the backup shouldn't start when the primary finishes within the delay"
        );
    });
}

#[test]
fn hedged_starts_the_backup_after_the_delay() {
    run_test(paused, async {
        let (primary, backup) = (Probe::new(), Probe::new());
        let start = Instant::now();
        let winner = within(
            "hedged",
            hedged(
                primary.work(1_000, "primary"),
                backup.work(50, "backup"),
                ms(100),
            ),
        )
        .await;
        assert_eq!(winner, "backup");
        assert_eq!(
            start.elapsed(),
            ms(150),
            "the backup starts after 100 ms and takes 50"
        );
        assert!(primary.cancelled(), "the primary should be cancelled");
    });
}

#[test]
fn hedged_keeps_the_primary_running_after_the_delay() {
    run_test(paused, async {
        let (primary, backup) = (Probe::new(), Probe::new());
        let start = Instant::now();
        let winner = within(
            "hedged",
            hedged(
                primary.work(130, "primary"),
                backup.work(100, "backup"),
                ms(100),
            ),
        )
        .await;
        assert_eq!(winner, "primary");
        assert_eq!(start.elapsed(), ms(130));
        assert!(
            backup.started() && backup.cancelled(),
            "the backup should start at 100 ms and be cancelled when the primary finishes at 130 ms"
        );
    });
}

// ---------------------------------------------------------------------------
// batch
// ---------------------------------------------------------------------------

/// Runs `batch` as a task of its own, with `feed` sending it items, and
/// returns every batch it sent, each with when it arrived (milliseconds after
/// the start), and when `batch` returned. `feed` gets the item sender and the
/// start time; the input closes when `feed` finishes.
async fn run_batch<F, Fut>(
    max_size: usize,
    max_wait: Duration,
    feed: F,
) -> (Vec<(u64, Vec<u32>)>, u64)
where
    F: FnOnce(mpsc::Sender<u32>, Instant) -> Fut,
    Fut: Future<Output = ()> + Send + 'static,
{
    let start = Instant::now();
    let (item_tx, item_rx) = mpsc::channel(16);
    let (batch_tx, mut batch_rx) = mpsc::channel(16);
    let batcher = tokio::spawn(batch(item_rx, batch_tx, max_size, max_wait));
    tokio::spawn(feed(item_tx, start));
    let mut batches = Vec::new();
    while let Some(sent) = within("waiting for the next batch", batch_rx.recv()).await {
        batches.push((millis(start.elapsed()), sent));
    }
    let returned = millis(start.elapsed());
    within("batch", batcher).await.expect("batch panicked");
    (batches, returned)
}

#[test]
fn batch_sends_full_batches_right_away() {
    run_test(paused, async {
        let (batches, returned) = run_batch(3, ms(1_000), |items, start| async move {
            for item in 1..=7 {
                items.send(item).await.unwrap();
            }
            sleep_until(start + ms(2_000)).await;
        })
        .await;
        assert_eq!(
            batches,
            [(0, vec![1, 2, 3]), (0, vec![4, 5, 6]), (1_000, vec![7])],
            "(sent after ms, batch)"
        );
        assert_eq!(returned, 2_000, "batch should return when its input closes");
    });
}

#[test]
fn batch_times_each_batch_from_its_first_item() {
    run_test(paused, async {
        let (batches, _) = run_batch(10, ms(100), |items, start| async move {
            for (at, item) in [(0, 1), (30, 2), (150, 3), (180, 4)] {
                sleep_until(start + ms(at)).await;
                items.send(item).await.unwrap();
            }
            sleep_until(start + ms(1_000)).await;
        })
        .await;
        assert_eq!(
            batches,
            [(100, vec![1, 2]), (250, vec![3, 4])],
            "(sent after ms, batch)"
        );
    });
}

#[test]
fn batch_sends_what_is_left_when_the_input_closes() {
    run_test(paused, async {
        let (batches, returned) = run_batch(10, ms(1_000), |items, start| async move {
            items.send(1).await.unwrap();
            items.send(2).await.unwrap();
            sleep_until(start + ms(10)).await;
        })
        .await;
        assert_eq!(
            batches,
            [(10, vec![1, 2])],
            "the last batch should go out as soon as the input closes"
        );
        assert_eq!(returned, 10);
    });
}

#[test]
fn batch_never_sends_an_empty_batch() {
    run_test(paused, async {
        let (batches, returned) = run_batch(1, ms(100), |items, start| async move {
            items.send(1).await.unwrap();
            sleep_until(start + ms(500)).await;
            items.send(2).await.unwrap();
            sleep_until(start + ms(1_000)).await;
        })
        .await;
        assert_eq!(
            batches,
            [(0, vec![1]), (500, vec![2])],
            "(sent after ms, batch)"
        );
        assert_eq!(returned, 1_000);
    });
}

#[test]
fn batch_with_no_items_sends_nothing() {
    run_test(paused, async {
        let (batches, returned) = run_batch(5, ms(100), |items, start| async move {
            let _open = items;
            sleep_until(start + ms(1_000)).await;
        })
        .await;
        assert!(batches.is_empty(), "no batches expected, got {batches:?}");
        assert_eq!(returned, 1_000);
    });
}

#[test]
fn batch_keeps_every_item_in_order() {
    run_test(paused, async {
        let (batches, _) = run_batch(7, ms(20), |items, _start| async move {
            let mut seed = 7_u32;
            for item in 0..1_000 {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                if seed % 4 == 0 {
                    sleep(ms(u64::from(seed % 30))).await;
                }
                items.send(item).await.unwrap();
            }
        })
        .await;
        let items: Vec<u32> = batches
            .iter()
            .flat_map(|(_, batch)| batch.iter().copied())
            .collect();
        assert_eq!(
            items,
            (0..1_000).collect::<Vec<_>>(),
            "every item, once, in order"
        );
        assert!(
            batches
                .iter()
                .all(|(_, batch)| (1..=7).contains(&batch.len())),
            "every batch should hold 1 to 7 items"
        );
    });
}

#[test]
fn batch_stops_when_nobody_receives_batches() {
    run_test(paused, async {
        let (item_tx, item_rx) = mpsc::channel(16);
        let (batch_tx, batch_rx) = mpsc::channel(16);
        drop(batch_rx);
        let batcher = tokio::spawn(batch(item_rx, batch_tx, 1, ms(100)));
        let _ = item_tx.send(1).await;
        within("batch", batcher).await.expect("batch panicked");
        assert!(
            item_tx.send(2).await.is_err(),
            "batch should have stopped reading items"
        );
    });
}
