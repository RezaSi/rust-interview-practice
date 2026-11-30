use std::sync::{Arc, Barrier, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use challenge_20::{CallError, CircuitBreaker, Config, ManualClock, Metrics, State};

const TIMEOUT: Duration = Duration::from_secs(30);
const WAIT: Duration = Duration::from_secs(2);

fn breaker(trip_after: u64, half_open_trials: u64) -> (CircuitBreaker<ManualClock>, ManualClock) {
    let clock = ManualClock::new();
    let config = Config {
        trip_after,
        open_timeout: TIMEOUT,
        half_open_trials,
    };
    (CircuitBreaker::with_clock(config, clock.clone()), clock)
}

fn succeed(breaker: &CircuitBreaker<ManualClock>) -> Result<&'static str, CallError<String>> {
    breaker.call(|| Ok("ok"))
}

fn fail(breaker: &CircuitBreaker<ManualClock>) -> Result<(), CallError<String>> {
    breaker.call(|| Err("boom".to_string()))
}

/// Trips a fresh breaker and moves the clock past the open timeout.
fn half_open(half_open_trials: u64) -> (CircuitBreaker<ManualClock>, ManualClock) {
    let (breaker, clock) = breaker(1, half_open_trials);
    let _ = fail(&breaker);
    clock.advance(TIMEOUT);
    (breaker, clock)
}

#[test]
fn a_closed_breaker_passes_calls_through() {
    let (breaker, _) = breaker(3, 1);

    assert_eq!(succeed(&breaker), Ok("ok"));
    assert_eq!(breaker.state(), State::Closed);
}

#[test]
fn errors_from_the_operation_come_back_wrapped() {
    let (breaker, _) = breaker(3, 1);

    assert_eq!(fail(&breaker), Err(CallError::Inner("boom".to_string())));
    assert_eq!(
        breaker.state(),
        State::Closed,
        "one failure doesn't trip a breaker with trip_after = 3"
    );
}

#[test]
fn opens_after_enough_consecutive_failures() {
    let (breaker, _) = breaker(3, 1);

    let _ = fail(&breaker);
    let _ = fail(&breaker);
    assert_eq!(breaker.state(), State::Closed);

    let _ = fail(&breaker);
    assert_eq!(breaker.state(), State::Open);
}

#[test]
fn a_success_resets_the_failure_streak() {
    let (breaker, _) = breaker(3, 1);

    let _ = fail(&breaker);
    let _ = fail(&breaker);
    let _ = succeed(&breaker);
    let _ = fail(&breaker);
    let _ = fail(&breaker);

    assert_eq!(breaker.state(), State::Closed);
}

#[test]
fn an_open_breaker_fails_fast() {
    let (breaker, _) = breaker(1, 1);
    let _ = fail(&breaker);
    let mut ran = false;

    let result = breaker.call(|| {
        ran = true;
        Ok::<_, String>(())
    });

    assert_eq!(result, Err(CallError::Open));
    assert!(!ran, "the operation must not run while the circuit is open");
}

#[test]
fn half_open_once_the_timeout_has_passed() {
    let (breaker, clock) = breaker(1, 1);
    let _ = fail(&breaker);

    clock.advance(TIMEOUT - Duration::from_millis(1));
    assert_eq!(breaker.state(), State::Open);
    assert_eq!(succeed(&breaker), Err(CallError::Open));

    clock.advance(Duration::from_millis(1));
    assert_eq!(breaker.state(), State::HalfOpen);
}

#[test]
fn successful_trials_close_the_circuit_and_reset_the_metrics() {
    let (breaker, _) = half_open(2);

    assert_eq!(succeed(&breaker), Ok("ok"));
    assert_eq!(breaker.state(), State::HalfOpen, "one of two trials done");
    assert_eq!(succeed(&breaker), Ok("ok"));

    assert_eq!(breaker.state(), State::Closed);
    assert_eq!(breaker.metrics(), Metrics::default());
}

#[test]
fn a_failed_trial_opens_the_circuit_again() {
    let (breaker, clock) = half_open(3);

    assert_eq!(fail(&breaker), Err(CallError::Inner("boom".to_string())));
    assert_eq!(breaker.state(), State::Open);

    clock.advance(TIMEOUT - Duration::from_millis(1));
    assert_eq!(
        breaker.state(),
        State::Open,
        "the timeout starts again from the failed trial"
    );
    clock.advance(Duration::from_millis(1));
    assert_eq!(breaker.state(), State::HalfOpen);
}

#[test]
fn metrics_count_what_happened() {
    let (breaker, _) = breaker(5, 1);

    let _ = succeed(&breaker);
    let _ = fail(&breaker);
    let _ = succeed(&breaker);
    let _ = fail(&breaker);
    let _ = fail(&breaker);

    assert_eq!(
        breaker.metrics(),
        Metrics {
            requests: 5,
            successes: 2,
            failures: 3,
            consecutive_failures: 2,
        }
    );
}

#[test]
fn rejected_calls_are_not_requests() {
    let (breaker, _) = breaker(1, 1);
    let _ = fail(&breaker);
    let _ = succeed(&breaker);
    let _ = succeed(&breaker);

    assert_eq!(breaker.metrics().requests, 1);
}

#[test]
fn state_changes_are_reported() {
    let changes = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&changes);
    let clock = ManualClock::new();
    let breaker = CircuitBreaker::with_clock(
        Config {
            trip_after: 2,
            open_timeout: TIMEOUT,
            half_open_trials: 1,
        },
        clock.clone(),
    )
    .on_state_change(move |from, to| recorded.lock().unwrap().push((from, to)));

    let _ = fail(&breaker);
    let _ = fail(&breaker);
    clock.advance(TIMEOUT);
    let _ = succeed(&breaker);

    assert_eq!(
        *changes.lock().unwrap(),
        [
            (State::Closed, State::Open),
            (State::Open, State::HalfOpen),
            (State::HalfOpen, State::Closed),
        ]
    );
}

#[test]
fn operations_run_without_holding_the_lock() {
    let (breaker, _) = breaker(3, 1);
    let breaker = &breaker;
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (quick_tx, quick_rx) = mpsc::channel();

    thread::scope(|scope| {
        let slow = scope.spawn(move || {
            breaker.call(move || {
                started_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Ok::<_, String>("slow")
            })
        });
        started_rx.recv().unwrap();

        scope.spawn(move || {
            let _ = quick_tx.send((breaker.state(), succeed(breaker)));
        });
        let quick = quick_rx.recv_timeout(WAIT);
        release_tx.send(()).unwrap();

        assert_eq!(slow.join().unwrap(), Ok("slow"));
        let (state, result) =
            quick.expect("state() and call() blocked while another call's operation was running");
        assert_eq!(state, State::Closed);
        assert_eq!(result, Ok("ok"));
    });
}

#[test]
fn trial_slots_are_limited() {
    let (breaker, _) = half_open(1);
    let breaker = &breaker;
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (second_tx, second_rx) = mpsc::channel();

    thread::scope(|scope| {
        let trial = scope.spawn(move || {
            breaker.call(move || {
                started_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Ok::<_, String>("trial")
            })
        });
        started_rx.recv().unwrap();

        scope.spawn(move || {
            let _ = second_tx.send(succeed(breaker));
        });
        let second = second_rx.recv_timeout(WAIT);
        release_tx.send(()).unwrap();

        assert_eq!(trial.join().unwrap(), Ok("trial"));
        assert_eq!(
            second.expect("the second call blocked"),
            Err(CallError::TooManyRequests)
        );
        assert_eq!(breaker.state(), State::Closed, "the one trial succeeded");
    });
}

#[test]
fn results_from_before_a_state_change_are_ignored() {
    let (breaker, _) = breaker(1, 1);
    let breaker = &breaker;
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (tripped_tx, tripped_rx) = mpsc::channel();

    thread::scope(|scope| {
        let slow = scope.spawn(move || {
            breaker.call(move || {
                started_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Ok::<_, String>("late")
            })
        });
        started_rx.recv().unwrap();

        // This failure trips the breaker while the slow call is still running.
        scope.spawn(move || {
            let _ = tripped_tx.send(fail(breaker));
        });
        let tripped = tripped_rx.recv_timeout(WAIT);
        release_tx.send(()).unwrap();
        assert_eq!(
            slow.join().unwrap(),
            Ok("late"),
            "the caller still gets its result"
        );
        assert!(tripped.is_ok(), "the failing call blocked");
    });

    assert_eq!(breaker.state(), State::Open);
    assert_eq!(
        breaker.metrics(),
        Metrics {
            requests: 2,
            successes: 0,
            failures: 1,
            consecutive_failures: 1,
        },
        "a success that started before the circuit opened must not count"
    );
}

#[test]
fn concurrent_calls_are_all_counted() {
    let (breaker, _) = breaker(1_000_000, 1);
    let start = Barrier::new(8);

    thread::scope(|scope| {
        for t in 0..8 {
            let (breaker, start) = (&breaker, &start);
            scope.spawn(move || {
                start.wait();
                for i in 0..100 {
                    if (t + i) % 2 == 0 {
                        let _ = succeed(breaker);
                    } else {
                        let _ = fail(breaker);
                    }
                }
            });
        }
    });

    let metrics = breaker.metrics();
    assert_eq!(
        (metrics.requests, metrics.successes, metrics.failures),
        (800, 400, 400)
    );
}

#[test]
fn errors_explain_themselves() {
    assert_eq!(
        CallError::<String>::Open.to_string(),
        "circuit breaker is open"
    );
    assert_eq!(
        CallError::<String>::TooManyRequests.to_string(),
        "too many requests in half-open state"
    );
    assert_eq!(CallError::Inner("boom").to_string(), "boom");
}
