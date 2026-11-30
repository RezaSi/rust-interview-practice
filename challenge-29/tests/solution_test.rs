use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use challenge_29::{
    Algorithm, Clock, Config, ConfigError, FixedWindow, ManualClock, Metrics, RateLimiter,
    SlidingWindow, TokenBucket, WaitError, new_limiter,
};

thread_local! {
    static LIVE_BYTES: Cell<isize> = const { Cell::new(0) };
}

fn track(delta: isize) {
    let _ = LIVE_BYTES.try_with(|bytes| bytes.set(bytes.get() + delta));
}

/// Keeps a per-thread count of the heap bytes in use, so a test can check
/// that the sliding window forgets permits that no longer count.
struct TrackingAllocator;

// SAFETY: every call is forwarded unchanged to the system allocator; the only
// extra work is updating a thread-local counter, which doesn't allocate.
unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        track(layout.size() as isize);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        track(-(layout.size() as isize));
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        track(new_size as isize - layout.size() as isize);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: TrackingAllocator = TrackingAllocator;

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// How many of `attempts` calls to `allow` succeed.
fn allowed(limiter: &dyn RateLimiter, attempts: usize) -> usize {
    (0..attempts).filter(|_| limiter.allow()).count()
}

/// Calls `limiter.wait_n` on another thread and gives it 5 seconds, so that a
/// wait that never returns fails the test instead of hanging it.
fn wait_n(limiter: &Arc<dyn RateLimiter>, n: u32, timeout: Duration) -> Result<(), WaitError> {
    let limiter = Arc::clone(limiter);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(limiter.wait_n(n, timeout));
    });
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => panic!(
            "wait_n({n}, {timeout:?}) didn't return within 5 seconds; when time_until \
             says the permits are available, allow_n has to grant them"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("wait_n({n}, {timeout:?}) panicked"),
    }
}

#[test]
fn token_bucket_starts_full() {
    let bucket = TokenBucket::with_clock(10, 5, ManualClock::new());
    assert_eq!(allowed(&bucket, 10), 5, "a new bucket holds its burst");
    assert_eq!((bucket.limit(), bucket.burst()), (10, 5));
}

#[test]
fn token_bucket_refills_at_its_rate_up_to_its_burst() {
    let clock = ManualClock::new();
    let bucket = TokenBucket::with_clock(10, 5, clock.clone());
    assert_eq!(allowed(&bucket, 5), 5);
    assert!(!bucket.allow());
    clock.advance(ms(100));
    assert_eq!(allowed(&bucket, 5), 1, "10 per second is one every 100 ms");
    clock.advance(ms(350));
    assert_eq!(
        allowed(&bucket, 5),
        3,
        "350 ms adds three and a half permits"
    );
    clock.advance(ms(50));
    assert_eq!(
        allowed(&bucket, 5),
        1,
        "and the half left over still counts"
    );
    clock.advance(Duration::from_secs(60));
    assert_eq!(allowed(&bucket, 10), 5, "never more than the burst");
}

#[test]
fn token_bucket_counts_fractions_exactly() {
    // 3 permits per second, with time arriving 200 ms at a time: 0.6 of a
    // permit per step. Rounding down to whole permits on every step loses
    // all of them.
    let clock = ManualClock::new();
    let bucket = TokenBucket::with_clock(3, 3, clock.clone());
    assert_eq!(allowed(&bucket, 3), 3);
    let granted: Vec<bool> = (0..5)
        .map(|_| {
            clock.advance(ms(200));
            bucket.allow()
        })
        .collect();
    assert_eq!(granted, [false, true, false, true, true]);

    // 2 permits per second, checked every 50 ms: exactly one permit after
    // 500 ms. Adding 0.1 ten times in floating point gives 0.9999999999999999.
    let bucket = TokenBucket::with_clock(2, 2, clock.clone());
    assert_eq!(allowed(&bucket, 2), 2);
    let granted: Vec<bool> = (0..10)
        .map(|_| {
            clock.advance(ms(50));
            bucket.allow()
        })
        .collect();
    let mut expected = [false; 10];
    expected[9] = true;
    assert_eq!(granted, expected, "the permit is complete at 500 ms");
}

#[test]
fn token_bucket_allow_n_is_all_or_nothing() {
    let bucket = TokenBucket::with_clock(10, 5, ManualClock::new());
    assert!(bucket.allow_n(3));
    assert!(!bucket.allow_n(3), "only 2 permits are left");
    assert!(bucket.allow_n(2), "the call that failed didn't take any");
    assert!(!bucket.allow_n(1));
}

#[test]
fn token_bucket_time_until() {
    let clock = ManualClock::new();
    let bucket = TokenBucket::with_clock(10, 5, clock.clone());
    assert_eq!(bucket.time_until(5), Some(Duration::ZERO));
    assert!(bucket.allow_n(5));
    assert_eq!(bucket.time_until(1), Some(ms(100)));
    assert_eq!(bucket.time_until(3), Some(ms(300)));
    clock.advance(ms(30));
    assert_eq!(bucket.time_until(1), Some(ms(70)));
    assert_eq!(bucket.time_until(6), None, "the bucket never holds 6");
}

#[test]
fn wait_sleeps_until_permits_are_available() {
    let clock = ManualClock::new();
    let bucket: Arc<dyn RateLimiter> = Arc::new(TokenBucket::with_clock(10, 1, clock.clone()));
    assert!(bucket.allow());
    let start = clock.now();
    assert_eq!(wait_n(&bucket, 1, Duration::from_secs(1)), Ok(()));
    assert_eq!(
        clock.now() - start,
        ms(100),
        "the next permit came 100 ms later"
    );
    assert_eq!(
        wait_n(&bucket, 1, ms(100)),
        Ok(()),
        "waiting exactly as long as the timeout is fine"
    );
    assert_eq!(clock.now() - start, ms(200));
}

#[test]
fn wait_gives_up_without_sleeping() {
    let clock = ManualClock::new();
    let bucket: Arc<dyn RateLimiter> = Arc::new(TokenBucket::with_clock(10, 1, clock.clone()));
    assert!(bucket.allow());
    let start = clock.now();
    assert_eq!(wait_n(&bucket, 1, ms(50)), Err(WaitError::Timeout));
    assert_eq!(
        clock.now(),
        start,
        "the permit was 100 ms away, so there was no point sleeping"
    );
    assert_eq!(
        wait_n(&bucket, 2, Duration::from_secs(3600)),
        Err(WaitError::ExceedsBurst)
    );
}

#[test]
fn wait_uses_the_real_clock() {
    let bucket: Arc<dyn RateLimiter> = Arc::new(TokenBucket::new(20, 1));
    assert!(bucket.allow());
    let start = Instant::now();
    assert_eq!(wait_n(&bucket, 1, Duration::from_secs(5)), Ok(()));
    assert!(
        start.elapsed() >= ms(45),
        "the next permit was 50 ms away, but wait returned after {:?}",
        start.elapsed()
    );
}

#[test]
fn fixed_window_counts_per_window() {
    let clock = ManualClock::new();
    let limiter = FixedWindow::with_clock(3, ms(100), clock.clone());
    assert_eq!(allowed(&limiter, 5), 3);
    clock.advance(ms(99));
    assert!(!limiter.allow(), "still the first window");
    clock.advance(ms(1));
    assert_eq!(allowed(&limiter, 5), 3, "a new window started at 100 ms");
    clock.advance(ms(250));
    assert_eq!(allowed(&limiter, 5), 3, "and another at 300 ms");
    assert_eq!((limiter.limit(), limiter.burst()), (3, 3));
}

#[test]
fn fixed_window_allows_bursts_at_the_boundary() {
    // The weak spot of fixed windows: the end of one window and the start of
    // the next together allow twice the limit in a moment.
    let clock = ManualClock::new();
    let limiter = FixedWindow::with_clock(3, ms(100), clock.clone());
    clock.advance(ms(99));
    assert_eq!(allowed(&limiter, 3), 3);
    clock.advance(ms(2));
    assert_eq!(allowed(&limiter, 3), 3);
}

#[test]
fn fixed_window_time_until() {
    let clock = ManualClock::new();
    let limiter = FixedWindow::with_clock(2, ms(100), clock.clone());
    clock.advance(ms(30));
    assert_eq!(limiter.time_until(2), Some(Duration::ZERO));
    assert!(limiter.allow_n(2));
    assert_eq!(
        limiter.time_until(1),
        Some(ms(70)),
        "the next window starts at 100 ms"
    );
    assert_eq!(limiter.time_until(3), None);
    let limiter: Arc<dyn RateLimiter> = Arc::new(limiter);
    let start = clock.now();
    assert_eq!(wait_n(&limiter, 1, Duration::from_secs(1)), Ok(()));
    assert_eq!(clock.now() - start, ms(70));
}

#[test]
fn sliding_window_counts_the_last_window() {
    let clock = ManualClock::new();
    let limiter = SlidingWindow::with_clock(2, ms(100), clock.clone());
    assert!(limiter.allow() && limiter.allow());
    assert!(!limiter.allow());
    clock.advance(ms(60));
    assert!(!limiter.allow(), "both permits still count");
    clock.advance(ms(40));
    assert_eq!(
        allowed(&limiter, 3),
        2,
        "the permits from 0 ms stopped counting at 100 ms"
    );
    assert_eq!((limiter.limit(), limiter.burst()), (2, 2));
}

#[test]
fn sliding_window_has_no_boundary_burst() {
    let clock = ManualClock::new();
    let limiter = SlidingWindow::with_clock(3, ms(100), clock.clone());
    clock.advance(ms(99));
    assert_eq!(allowed(&limiter, 3), 3);
    clock.advance(ms(2));
    assert!(
        !limiter.allow(),
        "the three permits from 99 ms count until 199 ms"
    );
    clock.advance(ms(98));
    assert_eq!(allowed(&limiter, 3), 3);
}

#[test]
fn sliding_window_time_until() {
    let clock = ManualClock::new();
    let limiter = SlidingWindow::with_clock(2, ms(100), clock.clone());
    assert!(limiter.allow());
    clock.advance(ms(40));
    assert!(limiter.allow());
    clock.advance(ms(10));
    assert_eq!(
        limiter.time_until(1),
        Some(ms(50)),
        "the permit from 0 ms stops counting at 100 ms"
    );
    assert_eq!(
        limiter.time_until(2),
        Some(ms(90)),
        "and the one from 40 ms at 140 ms"
    );
    assert_eq!(limiter.time_until(3), None);
    let limiter: Arc<dyn RateLimiter> = Arc::new(limiter);
    let start = clock.now();
    assert_eq!(wait_n(&limiter, 2, Duration::from_secs(1)), Ok(()));
    assert_eq!(clock.now() - start, ms(90));
}

#[test]
fn sliding_window_forgets_old_permits() {
    // 20,000 permits, one every 10 ms, with room for 100 per second. Only
    // the last second's permits need remembering.
    let clock = ManualClock::new();
    let limiter = SlidingWindow::with_clock(100, Duration::from_secs(1), clock.clone());
    let before = LIVE_BYTES.with(Cell::get);
    for _ in 0..20_000 {
        clock.advance(ms(10));
        assert!(limiter.allow());
    }
    let growth = LIVE_BYTES.with(Cell::get) - before;
    assert!(
        growth < 64 * 1024,
        "the limiter only needs the last 100 permits, but its memory grew by {growth} bytes"
    );
}

#[test]
fn metrics_and_reset() {
    let clock = ManualClock::new();
    let limiters: [(&str, Box<dyn RateLimiter>); 3] = [
        (
            "TokenBucket",
            Box::new(TokenBucket::with_clock(5, 5, clock.clone())),
        ),
        (
            "FixedWindow",
            Box::new(FixedWindow::with_clock(
                5,
                Duration::from_secs(1),
                clock.clone(),
            )),
        ),
        (
            "SlidingWindow",
            Box::new(SlidingWindow::with_clock(
                5,
                Duration::from_secs(1),
                clock.clone(),
            )),
        ),
    ];
    for (name, limiter) in &limiters {
        assert_eq!(allowed(limiter.as_ref(), 10), 5, "{name}");
        assert_eq!(
            limiter.metrics(),
            Metrics {
                allowed: 5,
                denied: 5
            },
            "{name}"
        );
        limiter.reset();
        assert_eq!(
            limiter.metrics(),
            Metrics::default(),
            "{name}: reset clears the metrics"
        );
        assert_eq!(
            allowed(limiter.as_ref(), 10),
            5,
            "{name}: reset makes every permit available again"
        );
    }
}

#[test]
fn limiters_can_be_shared_between_threads() {
    // Time stands still, so exactly 50 of the 800 calls can succeed.
    let clock = ManualClock::new();
    let limiters: [(&str, Arc<dyn RateLimiter>); 3] = [
        (
            "TokenBucket",
            Arc::new(TokenBucket::with_clock(10, 50, clock.clone())),
        ),
        (
            "FixedWindow",
            Arc::new(FixedWindow::with_clock(
                50,
                Duration::from_secs(1),
                clock.clone(),
            )),
        ),
        (
            "SlidingWindow",
            Arc::new(SlidingWindow::with_clock(
                50,
                Duration::from_secs(1),
                clock.clone(),
            )),
        ),
    ];
    for (name, limiter) in limiters {
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let limiter = Arc::clone(&limiter);
                thread::spawn(move || allowed(limiter.as_ref(), 100))
            })
            .collect();
        let total: usize = threads
            .into_iter()
            .map(|thread| thread.join().expect("a thread panicked"))
            .sum();
        assert_eq!(total, 50, "{name}");
        assert_eq!(
            limiter.metrics(),
            Metrics {
                allowed: 50,
                denied: 750
            },
            "{name}"
        );
    }
}

#[test]
fn algorithms_parse_from_their_names() {
    assert_eq!("token_bucket".parse(), Ok(Algorithm::TokenBucket));
    assert_eq!("sliding_window".parse(), Ok(Algorithm::SlidingWindow));
    assert_eq!("fixed_window".parse(), Ok(Algorithm::FixedWindow));
    assert_eq!(
        "leaky_bucket".parse::<Algorithm>(),
        Err(ConfigError::UnknownAlgorithm(String::from("leaky_bucket")))
    );
    assert!(
        "Token_Bucket".parse::<Algorithm>().is_err(),
        "names are case-sensitive"
    );
}

#[test]
fn new_limiter_builds_what_the_config_describes() {
    let clock = ManualClock::new();
    let config = |algorithm| Config {
        algorithm,
        rate: 4,
        burst: 2,
        window: Duration::from_secs(1),
    };
    let bucket = new_limiter(&config(Algorithm::TokenBucket), clock.clone()).unwrap();
    assert_eq!((bucket.limit(), bucket.burst()), (4, 2));
    assert_eq!(allowed(bucket.as_ref(), 10), 2);
    let fixed = new_limiter(&config(Algorithm::FixedWindow), clock.clone()).unwrap();
    assert_eq!((fixed.limit(), fixed.burst()), (4, 4));
    assert_eq!(allowed(fixed.as_ref(), 10), 4);
    let sliding = new_limiter(&config(Algorithm::SlidingWindow), clock.clone()).unwrap();
    assert_eq!(allowed(sliding.as_ref(), 10), 4);
    clock.advance(ms(250));
    assert_eq!(
        allowed(bucket.as_ref(), 10),
        1,
        "4 per second is one per 250 ms"
    );
    assert_eq!(allowed(fixed.as_ref(), 10), 0, "still the first window");
    assert_eq!(
        allowed(sliding.as_ref(), 10),
        0,
        "the window is a second long"
    );
}

#[test]
fn new_limiter_rejects_bad_configs() {
    let valid = Config {
        algorithm: Algorithm::TokenBucket,
        rate: 10,
        burst: 5,
        window: Duration::from_secs(1),
    };
    let cases = [
        (
            Config {
                rate: 0,
                ..valid.clone()
            },
            ConfigError::ZeroRate,
        ),
        (
            Config {
                burst: 0,
                ..valid.clone()
            },
            ConfigError::ZeroBurst,
        ),
        (
            Config {
                algorithm: Algorithm::FixedWindow,
                window: Duration::ZERO,
                ..valid.clone()
            },
            ConfigError::ZeroWindow,
        ),
        (
            Config {
                algorithm: Algorithm::SlidingWindow,
                window: Duration::ZERO,
                ..valid.clone()
            },
            ConfigError::ZeroWindow,
        ),
    ];
    for (config, expected) in cases {
        assert_eq!(
            new_limiter(&config, ManualClock::new()).err(),
            Some(expected),
            "{config:?}"
        );
    }
    // A setting the algorithm doesn't use can be anything.
    let bucket_without_window = Config {
        window: Duration::ZERO,
        ..valid.clone()
    };
    assert!(new_limiter(&bucket_without_window, ManualClock::new()).is_ok());
    let window_without_burst = Config {
        algorithm: Algorithm::FixedWindow,
        burst: 0,
        ..valid
    };
    assert!(new_limiter(&window_without_burst, ManualClock::new()).is_ok());
}
