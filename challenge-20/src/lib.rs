use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// Provided: clocks, configuration, states, metrics and errors
// ---------------------------------------------------------------------------

/// Where the breaker gets the current time from.
pub trait Clock: fmt::Debug + Send + Sync {
    fn now(&self) -> Instant;
}

/// The real clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// A clock that only moves when told to. Clones share the same time.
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
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Consecutive failures that open the circuit.
    pub trip_after: u64,
    /// How long the circuit stays open before letting trial calls through.
    pub open_timeout: Duration,
    /// How many trial calls run in the half-open state. If all of them
    /// succeed, the circuit closes.
    pub half_open_trials: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    Open,
    HalfOpen,
}

/// Counts since the circuit last closed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Metrics {
    /// Calls whose operation was allowed to run.
    pub requests: u64,
    pub successes: u64,
    pub failures: u64,
    /// Failures since the last success.
    pub consecutive_failures: u64,
}

/// Why a call through the breaker failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallError<E> {
    /// The circuit is open; the operation wasn't run.
    Open,
    /// The circuit is half-open and all trial slots are taken; the operation wasn't run.
    TooManyRequests,
    /// The operation ran and failed.
    Inner(E),
}

impl<E: fmt::Display> fmt::Display for CallError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CallError::Open => write!(f, "circuit breaker is open"),
            CallError::TooManyRequests => write!(f, "too many requests in half-open state"),
            CallError::Inner(error) => write!(f, "{error}"),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for CallError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CallError::Inner(error) => error.source(),
            _ => None,
        }
    }
}

type StateChangeHook = Box<dyn Fn(State, State) + Send + Sync>;

// ---------------------------------------------------------------------------
// The circuit breaker
// ---------------------------------------------------------------------------

/// Wraps calls to something unreliable and stops calling it while it's failing.
pub struct CircuitBreaker<C: Clock = SystemClock> {
    config: Config,
    clock: C,
    on_state_change: Option<StateChangeHook>,
    // TODO: add the breaker's mutable state, behind a Mutex.
}

impl CircuitBreaker<SystemClock> {
    /// A breaker using the real clock.
    pub fn new(config: Config) -> Self {
        Self::with_clock(config, SystemClock)
    }
}

impl<C: Clock> CircuitBreaker<C> {
    /// A breaker that reads the time from `clock`.
    pub fn with_clock(config: Config, clock: C) -> Self {
        todo!("create a closed breaker with {config:?} and {clock:?}")
    }

    /// Calls `hook(from, to)` after every state change.
    pub fn on_state_change(mut self, hook: impl Fn(State, State) + Send + Sync + 'static) -> Self {
        self.on_state_change = Some(Box::new(hook));
        self
    }

    /// Runs `operation` if the circuit allows it, and records the outcome.
    pub fn call<T, E>(&self, _operation: impl FnOnce() -> Result<T, E>) -> Result<T, CallError<E>> {
        todo!(
            "run an operation through a breaker with {:?}, {:?} and a hook: {}",
            self.config,
            self.clock,
            self.on_state_change.is_some()
        )
    }

    /// The current state. An open circuit whose timeout has passed reports `HalfOpen`.
    pub fn state(&self) -> State {
        todo!("report the current state")
    }

    /// The counts since the circuit last closed.
    pub fn metrics(&self) -> Metrics {
        todo!("report the metrics")
    }
}
