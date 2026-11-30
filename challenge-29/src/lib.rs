use std::error::Error;
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// Provided: clocks, metrics and errors
// ---------------------------------------------------------------------------

/// Where a limiter gets the time from, and how it waits.
pub trait Clock: fmt::Debug + Send + Sync {
    fn now(&self) -> Instant;
    fn sleep(&self, duration: Duration);
}

/// The real clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn sleep(&self, duration: Duration) {
        thread::sleep(duration);
    }
}

/// A clock that only moves when told to. Sleeping on it moves it forward
/// instead of waiting. Clones share the same time.
#[derive(Debug, Clone)]
pub struct ManualClock {
    start: Instant,
    elapsed: Arc<Mutex<Duration>>,
}

impl ManualClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
            elapsed: Arc::default(),
        }
    }

    pub fn advance(&self, by: Duration) {
        *self.elapsed.lock().unwrap() += by;
    }
}

impl Default for ManualClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Instant {
        self.start + *self.elapsed.lock().unwrap()
    }

    fn sleep(&self, duration: Duration) {
        self.advance(duration);
    }
}

/// How many `allow_n` calls were granted and denied since the limiter was
/// created or last reset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Metrics {
    pub allowed: u64,
    pub denied: u64,
}

impl Metrics {
    pub fn total(&self) -> u64 {
        self.allowed + self.denied
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitError {
    /// More permits were asked for than the limiter ever grants at once.
    ExceedsBurst,
    /// The permits wouldn't be available before the timeout.
    Timeout,
}

impl fmt::Display for WaitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WaitError::ExceedsBurst => write!(f, "more permits than the limiter grants at once"),
            WaitError::Timeout => write!(f, "permits not available before the timeout"),
        }
    }
}

impl Error for WaitError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    UnknownAlgorithm(String),
    ZeroRate,
    ZeroBurst,
    ZeroWindow,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::UnknownAlgorithm(name) => write!(f, "unknown algorithm {name:?}"),
            ConfigError::ZeroRate => write!(f, "the rate must be at least 1"),
            ConfigError::ZeroBurst => write!(f, "a token bucket's burst must be at least 1"),
            ConfigError::ZeroWindow => write!(f, "the window must be longer than zero"),
        }
    }
}

impl Error for ConfigError {}

// ---------------------------------------------------------------------------
// The rate limiter trait. Implement `wait_n` here, once, for every limiter.
// ---------------------------------------------------------------------------

pub trait RateLimiter: Send + Sync {
    /// Takes `n` permits if all of them are available now, and otherwise
    /// takes none. Never blocks. Every call counts in the metrics.
    fn allow_n(&self, n: u32) -> bool;

    /// How long until `n` permits are available, if nothing else takes any
    /// in the meantime: zero if they're available now, `None` if `n` is more
    /// than the limiter ever grants at once.
    fn time_until(&self, n: u32) -> Option<Duration>;

    /// Permits per period: per second for a token bucket, per window for the
    /// window limiters.
    fn limit(&self) -> u32;

    /// The most permits that can be granted at once.
    fn burst(&self) -> u32;

    /// Back to the state of a new limiter, with the metrics cleared.
    fn reset(&self);

    fn metrics(&self) -> Metrics;

    /// The clock the limiter reads the time from.
    fn clock(&self) -> &dyn Clock;

    fn allow(&self) -> bool {
        self.allow_n(1)
    }

    /// Takes `n` permits, sleeping on the limiter's clock until they're
    /// available. Fails with `ExceedsBurst` if they never can be, and with
    /// `Timeout`, without sleeping, if getting them would take longer than
    /// `timeout`.
    fn wait_n(&self, _n: u32, _timeout: Duration) -> Result<(), WaitError> {
        todo!("wait for permits")
    }

    fn wait(&self, timeout: Duration) -> Result<(), WaitError> {
        self.wait_n(1, timeout)
    }
}

// ---------------------------------------------------------------------------
// The three limiters
// ---------------------------------------------------------------------------

/// Holds up to `burst` permits and adds `rate` permits per second.
pub struct TokenBucket<C = SystemClock> {
    // Replace `_marker` with the fields your limiter needs.
    _marker: PhantomData<C>,
}

impl TokenBucket {
    pub fn new(rate: u32, burst: u32) -> Self {
        Self::with_clock(rate, burst, SystemClock)
    }
}

impl<C: Clock> TokenBucket<C> {
    /// Starts full. `rate` and `burst` are at least 1.
    pub fn with_clock(rate: u32, burst: u32, _clock: C) -> Self {
        todo!("create a token bucket that adds {rate} permits per second, up to {burst}")
    }
}

impl<C: Clock> RateLimiter for TokenBucket<C> {
    fn allow_n(&self, n: u32) -> bool {
        todo!("take {n} permits from the token bucket")
    }

    fn time_until(&self, n: u32) -> Option<Duration> {
        todo!("work out how long until the token bucket has {n} permits")
    }

    fn limit(&self) -> u32 {
        todo!("return the token bucket's rate")
    }

    fn burst(&self) -> u32 {
        todo!("return the token bucket's burst")
    }

    fn reset(&self) {
        todo!("refill the token bucket")
    }

    fn metrics(&self) -> Metrics {
        todo!("return the token bucket's metrics")
    }

    fn clock(&self) -> &dyn Clock {
        todo!("return the token bucket's clock")
    }
}

/// Grants `limit` permits per window. Windows start when the limiter is
/// created and follow each other: `[0, window)`, `[window, 2 * window)`, ...
pub struct FixedWindow<C = SystemClock> {
    // Replace `_marker` with the fields your limiter needs.
    _marker: PhantomData<C>,
}

impl FixedWindow {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self::with_clock(limit, window, SystemClock)
    }
}

impl<C: Clock> FixedWindow<C> {
    /// `limit` is at least 1 and `window` isn't zero.
    pub fn with_clock(limit: u32, window: Duration, _clock: C) -> Self {
        todo!("create a fixed window limiter for {limit} permits per {window:?}")
    }
}

impl<C: Clock> RateLimiter for FixedWindow<C> {
    fn allow_n(&self, n: u32) -> bool {
        todo!("take {n} permits from the current window")
    }

    fn time_until(&self, n: u32) -> Option<Duration> {
        todo!("work out how long until the fixed window has room for {n}")
    }

    fn limit(&self) -> u32 {
        todo!("return the fixed window's limit")
    }

    fn burst(&self) -> u32 {
        todo!("return the fixed window's burst")
    }

    fn reset(&self) {
        todo!("empty the current window")
    }

    fn metrics(&self) -> Metrics {
        todo!("return the fixed window's metrics")
    }

    fn clock(&self) -> &dyn Clock {
        todo!("return the fixed window's clock")
    }
}

/// Grants at most `limit` permits in any span of time `window` long. A
/// permit granted at time `t` counts until `t + window`.
pub struct SlidingWindow<C = SystemClock> {
    // Replace `_marker` with the fields your limiter needs.
    _marker: PhantomData<C>,
}

impl SlidingWindow {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self::with_clock(limit, window, SystemClock)
    }
}

impl<C: Clock> SlidingWindow<C> {
    /// `limit` is at least 1 and `window` isn't zero.
    pub fn with_clock(limit: u32, window: Duration, _clock: C) -> Self {
        todo!("create a sliding window limiter for {limit} permits per {window:?}")
    }
}

impl<C: Clock> RateLimiter for SlidingWindow<C> {
    fn allow_n(&self, n: u32) -> bool {
        todo!("take {n} permits if the last window has room")
    }

    fn time_until(&self, n: u32) -> Option<Duration> {
        todo!("work out how long until the sliding window has room for {n}")
    }

    fn limit(&self) -> u32 {
        todo!("return the sliding window's limit")
    }

    fn burst(&self) -> u32 {
        todo!("return the sliding window's burst")
    }

    fn reset(&self) {
        todo!("forget every permit the sliding window granted")
    }

    fn metrics(&self) -> Metrics {
        todo!("return the sliding window's metrics")
    }

    fn clock(&self) -> &dyn Clock {
        todo!("return the sliding window's clock")
    }
}

// ---------------------------------------------------------------------------
// Building a limiter from configuration
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    TokenBucket,
    SlidingWindow,
    FixedWindow,
}

/// Parses `"token_bucket"`, `"sliding_window"` and `"fixed_window"`.
impl FromStr for Algorithm {
    type Err = ConfigError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        todo!("parse the algorithm name {name:?}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub algorithm: Algorithm,
    /// Permits per second for a token bucket, per window otherwise.
    pub rate: u32,
    /// Only used by the token bucket.
    pub burst: u32,
    /// Only used by the window limiters.
    pub window: Duration,
}

/// Checks `config` and builds the limiter it describes.
pub fn new_limiter<C: Clock + 'static>(
    config: &Config,
    _clock: C,
) -> Result<Box<dyn RateLimiter>, ConfigError> {
    todo!("build a limiter from {config:?}")
}
