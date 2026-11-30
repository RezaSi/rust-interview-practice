use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep, sleep_until};
use tokio_challenge_4::{Connection, Handler, ServerConfig, ShutdownReport, serve};
use tokio_util::sync::CancellationToken;

use Behavior::{Busy, Panics, Polite};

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

// ---------------------------------------------------------------------------
// A scripted handler
// ---------------------------------------------------------------------------

/// What the fake handler does with a connection.
#[derive(Debug, Clone, Copy)]
enum Behavior {
    /// Works for this many milliseconds and ignores the shutdown token.
    Busy(u64),
    /// Works for this many milliseconds, but wraps up 10 ms after shutdown
    /// starts.
    Polite(u64),
    /// Panics after this many milliseconds.
    Panics(u64),
}

/// How a handler's work ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum End {
    Finished,
    WrappedUp,
    Panicked,
    /// Dropped before it ended, which is what aborting a task does.
    Dropped,
}

#[derive(Debug, Clone, Default)]
struct Record {
    /// Milliseconds after the start.
    started: Option<u64>,
    token_cancelled_at_start: bool,
    /// How it ended, and when.
    ended: Option<(End, u64)>,
}

struct FakeHandler {
    start: Instant,
    behaviors: HashMap<u32, Behavior>,
    records: Mutex<BTreeMap<u32, Record>>,
    running: AtomicUsize,
    most_at_once: AtomicUsize,
}

impl FakeHandler {
    fn now(&self) -> u64 {
        millis(self.start.elapsed())
    }

    fn started(&self, id: u32, token_cancelled: bool) {
        let running = self.running.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_at_once.fetch_max(running, Ordering::SeqCst);
        let mut records = self.records.lock().unwrap();
        let record = records.entry(id).or_default();
        record.started = Some(self.now());
        record.token_cancelled_at_start = token_cancelled;
    }

    /// Records the first way a handler ended; later calls change nothing.
    fn ended(&self, id: u32, how: End) {
        let mut records = self.records.lock().unwrap();
        let record = records.entry(id).or_default();
        if record.ended.is_none() {
            record.ended = Some((how, self.now()));
            self.running.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

/// Records a handler as dropped if it goes away before it ended.
struct EndGuard<'a> {
    handler: &'a FakeHandler,
    id: u32,
}

impl Drop for EndGuard<'_> {
    fn drop(&mut self) {
        self.handler.ended(self.id, End::Dropped);
    }
}

impl Handler for FakeHandler {
    fn handle(
        &self,
        connection: Connection,
        shutdown: CancellationToken,
    ) -> impl Future<Output = ()> + Send {
        let id = connection.id;
        let behavior = self.behaviors.get(&id).copied().unwrap_or(Busy(0));
        async move {
            self.started(id, shutdown.is_cancelled());
            let _guard = EndGuard { handler: self, id };
            match behavior {
                Busy(millis) => {
                    sleep(ms(millis)).await;
                    self.ended(id, End::Finished);
                }
                Polite(millis) => {
                    tokio::select! {
                        () = sleep(ms(millis)) => self.ended(id, End::Finished),
                        () = shutdown.cancelled() => {
                            sleep(ms(10)).await;
                            self.ended(id, End::WrappedUp);
                        }
                    }
                }
                Panics(millis) => {
                    sleep(ms(millis)).await;
                    self.ended(id, End::Panicked);
                    panic!("connection {id}'s handler panics on purpose");
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Running a scenario
// ---------------------------------------------------------------------------

struct Scenario {
    /// Connections: when each arrives (ms after the start), its id, and what
    /// its handler does.
    arrivals: Vec<(u64, u32, Behavior)>,
    /// When the shutdown signal fires; never if `None`.
    signal_at: Option<u64>,
    /// When the connection channel closes; never if `None`.
    close_at: Option<u64>,
    max_concurrent: usize,
    grace_ms: u64,
}

impl Scenario {
    fn new(arrivals: &[(u64, u32, Behavior)]) -> Self {
        Self {
            arrivals: arrivals.to_vec(),
            signal_at: None,
            close_at: None,
            max_concurrent: 100,
            grace_ms: 1_000,
        }
    }
}

struct Outcome {
    report: ShutdownReport,
    /// When `serve` returned, in ms after the start.
    returned_at: u64,
    records: BTreeMap<u32, Record>,
    most_at_once: usize,
    /// Connections that couldn't be sent because the server had closed the
    /// channel.
    refused: Vec<u32>,
}

impl Outcome {
    fn started(&self, id: u32) -> Option<u64> {
        self.records.get(&id).and_then(|record| record.started)
    }

    fn ended(&self, id: u32) -> Option<(End, u64)> {
        self.records.get(&id).and_then(|record| record.ended)
    }
}

fn report(completed: usize, failed: usize, aborted: usize) -> ShutdownReport {
    ShutdownReport {
        completed,
        failed,
        aborted,
    }
}

async fn run(scenario: Scenario) -> Outcome {
    let start = Instant::now();
    let handler = Arc::new(FakeHandler {
        start,
        behaviors: scenario
            .arrivals
            .iter()
            .map(|&(_, id, behavior)| (id, behavior))
            .collect(),
        records: Mutex::default(),
        running: AtomicUsize::new(0),
        most_at_once: AtomicUsize::new(0),
    });

    let (connection_tx, connection_rx) = mpsc::channel(512);
    let refused = Arc::new(Mutex::new(Vec::new()));
    let (arrivals, close_at, refusals) = (
        scenario.arrivals.clone(),
        scenario.close_at,
        Arc::clone(&refused),
    );
    tokio::spawn(async move {
        for (at, id, _) in arrivals {
            sleep_until(start + ms(at)).await;
            if connection_tx.send(Connection { id }).await.is_err() {
                refusals.lock().unwrap().push(id);
            }
        }
        match close_at {
            Some(at) => sleep_until(start + ms(at)).await,
            None => std::future::pending::<()>().await,
        }
    });

    let signal_at = scenario.signal_at;
    let signal = async move {
        match signal_at {
            Some(at) => sleep_until(start + ms(at)).await,
            None => std::future::pending::<()>().await,
        }
    };
    let config = ServerConfig {
        max_concurrent: scenario.max_concurrent,
        grace: ms(scenario.grace_ms),
    };
    let report = within(
        "serve",
        serve(Arc::clone(&handler), connection_rx, signal, config),
    )
    .await;
    let returned_at = millis(start.elapsed());
    let refused = refused.lock().unwrap().clone();
    Outcome {
        report,
        returned_at,
        records: handler.records.lock().unwrap().clone(),
        most_at_once: handler.most_at_once.load(Ordering::SeqCst),
        refused,
    }
}

// ---------------------------------------------------------------------------
// Serving
// ---------------------------------------------------------------------------

#[test]
fn handles_connections_at_the_same_time() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(500),
            ..Scenario::new(&[(0, 1, Busy(100)), (0, 2, Busy(100)), (0, 3, Busy(100))])
        })
        .await;
        for id in 1..=3 {
            assert_eq!(outcome.started(id), Some(0), "connection {id} started at");
            assert_eq!(
                outcome.ended(id),
                Some((End::Finished, 100)),
                "connection {id} ended"
            );
        }
        assert_eq!(outcome.report, report(3, 0, 0));
        assert_eq!(
            outcome.returned_at, 500,
            "nothing was running when the signal came"
        );
    });
}

#[test]
fn runs_at_most_max_concurrent_handlers() {
    run_test(paused, async {
        let arrivals: Vec<_> = (1..=10).map(|id| (0, id, Busy(100))).collect();
        let outcome = run(Scenario {
            signal_at: Some(1_000),
            max_concurrent: 3,
            ..Scenario::new(&arrivals)
        })
        .await;
        assert_eq!(outcome.most_at_once, 3, "handlers running at the same time");
        let starts: Vec<_> = (1..=10).map(|id| outcome.started(id)).collect();
        assert_eq!(
            starts,
            [0, 0, 0, 100, 100, 100, 200, 200, 200, 300].map(Some),
            "when each connection started, in ms"
        );
        assert_eq!(outcome.report, report(10, 0, 0));
    });
}

#[test]
fn a_panicking_handler_does_not_stop_the_server() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(500),
            ..Scenario::new(&[(0, 1, Panics(50)), (0, 2, Busy(100)), (60, 3, Busy(100))])
        })
        .await;
        assert_eq!(outcome.ended(2), Some((End::Finished, 100)));
        assert_eq!(
            outcome.ended(3),
            Some((End::Finished, 160)),
            "a connection that arrives after the panic is still served"
        );
        assert_eq!(outcome.report, report(2, 1, 0));
    });
}

#[test]
fn a_panicking_handler_frees_its_slot() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(500),
            max_concurrent: 1,
            ..Scenario::new(&[(0, 1, Panics(50)), (0, 2, Busy(100))])
        })
        .await;
        assert_eq!(outcome.started(2), Some(50));
        assert_eq!(outcome.report, report(1, 1, 0));
    });
}

// ---------------------------------------------------------------------------
// Shutting down
// ---------------------------------------------------------------------------

#[test]
fn waits_for_running_handlers_after_the_signal() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(100),
            ..Scenario::new(&[(0, 1, Busy(300))])
        })
        .await;
        assert_eq!(outcome.ended(1), Some((End::Finished, 300)));
        assert_eq!(outcome.report, report(1, 0, 0));
        assert_eq!(
            outcome.returned_at, 300,
            "serve should return as soon as the last handler finishes"
        );
    });
}

#[test]
fn tells_every_handler_when_shutdown_starts() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(100),
            ..Scenario::new(&[(0, 1, Polite(5_000)), (50, 2, Polite(5_000))])
        })
        .await;
        for id in [1, 2] {
            let record = &outcome.records[&id];
            assert!(
                !record.token_cancelled_at_start,
                "connection {id}'s token was cancelled before shutdown started"
            );
            assert_eq!(
                record.ended,
                Some((End::WrappedUp, 110)),
                "connection {id} should wrap up 10 ms after the signal"
            );
        }
        assert_eq!(outcome.report, report(2, 0, 0));
        assert_eq!(outcome.returned_at, 110);
    });
}

#[test]
fn aborts_handlers_still_running_after_the_grace_period() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(100),
            grace_ms: 500,
            ..Scenario::new(&[(0, 1, Busy(5_000)), (0, 2, Busy(300))])
        })
        .await;
        assert_eq!(outcome.ended(2), Some((End::Finished, 300)));
        assert_eq!(
            outcome.ended(1),
            Some((End::Dropped, 600)),
            "the grace period starts with the shutdown, at 100 ms"
        );
        assert_eq!(outcome.report, report(1, 0, 1));
        assert_eq!(outcome.returned_at, 600);
    });
}

#[test]
fn a_zero_grace_period_aborts_right_away() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(100),
            grace_ms: 0,
            ..Scenario::new(&[(0, 1, Busy(1_000))])
        })
        .await;
        assert_eq!(outcome.ended(1), Some((End::Dropped, 100)));
        assert_eq!(outcome.report, report(0, 0, 1));
        assert_eq!(outcome.returned_at, 100);
    });
}

#[test]
fn stops_accepting_connections_when_shutdown_starts() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(100),
            ..Scenario::new(&[(0, 1, Busy(300)), (150, 2, Busy(10))])
        })
        .await;
        assert_eq!(
            outcome.started(2),
            None,
            "connection 2 arrived after shutdown started"
        );
        assert_eq!(
            outcome.refused,
            [2],
            "the channel should be closed once shutdown starts"
        );
        assert_eq!(outcome.report, report(1, 0, 0));
        assert_eq!(outcome.returned_at, 300);
    });
}

#[test]
fn connections_waiting_for_a_slot_are_not_served_after_shutdown_starts() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(100),
            max_concurrent: 1,
            ..Scenario::new(&[(0, 1, Busy(300)), (0, 2, Busy(100))])
        })
        .await;
        assert_eq!(outcome.started(2), None);
        assert_eq!(outcome.report, report(1, 0, 0));
        assert_eq!(outcome.returned_at, 300);
    });
}

#[test]
fn the_signal_is_noticed_while_every_slot_is_taken() {
    run_test(paused, async {
        let outcome = run(Scenario {
            signal_at: Some(100),
            max_concurrent: 2,
            grace_ms: 200,
            ..Scenario::new(&[(0, 1, Busy(1_000)), (0, 2, Busy(1_000)), (0, 3, Busy(10))])
        })
        .await;
        assert_eq!(outcome.started(3), None);
        assert_eq!(outcome.ended(1), Some((End::Dropped, 300)));
        assert_eq!(outcome.ended(2), Some((End::Dropped, 300)));
        assert_eq!(outcome.report, report(0, 0, 2));
        assert_eq!(outcome.returned_at, 300);
    });
}

#[test]
fn shuts_down_when_the_connections_close() {
    run_test(paused, async {
        let outcome = run(Scenario {
            close_at: Some(200),
            ..Scenario::new(&[(0, 1, Polite(5_000))])
        })
        .await;
        assert_eq!(outcome.ended(1), Some((End::WrappedUp, 210)));
        assert_eq!(outcome.report, report(1, 0, 0));
        assert_eq!(outcome.returned_at, 210);
    });
}

#[test]
fn returns_when_the_connections_close_with_nothing_running() {
    run_test(paused, async {
        let outcome = run(Scenario {
            close_at: Some(0),
            ..Scenario::new(&[])
        })
        .await;
        assert_eq!(outcome.report, ShutdownReport::default());
        assert_eq!(outcome.returned_at, 0);
    });
}

#[test]
fn a_busy_server_accounts_for_every_connection() {
    run_test(paused, async {
        // Arrivals and handler times are even numbers of milliseconds and the
        // signal and grace deadline odd ones, so nothing happens at the same
        // instant as the shutdown.
        let mut seed = 42_u32;
        let mut random = move |below: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            u64::from(seed % below)
        };
        let mut arrivals = Vec::new();
        let mut at = 0;
        for id in 1..=300 {
            at += 2 * random(4);
            let length = 2 * random(200);
            let behavior = match random(10) {
                0 => Panics(length),
                1..=4 => Polite(length),
                _ => Busy(length),
            };
            arrivals.push((at, id, behavior));
        }
        let (signal_at, grace) = (601, 50);
        let outcome = run(Scenario {
            signal_at: Some(signal_at),
            max_concurrent: 20,
            grace_ms: grace,
            ..Scenario::new(&arrivals)
        })
        .await;

        assert_eq!(
            outcome.most_at_once, 20,
            "handlers running at the same time"
        );
        let mut tally = HashMap::new();
        for (id, record) in &outcome.records {
            let started = record.started.expect("a handler that never started");
            assert!(
                started < signal_at,
                "connection {id} started at {started} ms, after shutdown started"
            );
            let (how, when) = record
                .ended
                .unwrap_or_else(|| panic!("connection {id}'s handler never ended"));
            if how == End::Dropped {
                assert_eq!(
                    when,
                    signal_at + grace,
                    "connection {id} was aborted at the wrong time"
                );
            }
            *tally.entry(how).or_insert(0) += 1;
        }
        let count = |how| tally.get(&how).copied().unwrap_or(0);
        assert_eq!(
            outcome.report,
            report(
                count(End::Finished) + count(End::WrappedUp),
                count(End::Panicked),
                count(End::Dropped)
            ),
            "the report should match how the handlers ended"
        );
        for how in [End::Finished, End::WrappedUp, End::Panicked, End::Dropped] {
            assert!(count(how) > 0, "the scenario should include {how:?}");
        }
        assert!(outcome.returned_at <= signal_at + grace);
    });
}
