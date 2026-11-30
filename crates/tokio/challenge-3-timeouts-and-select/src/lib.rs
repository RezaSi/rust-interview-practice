use std::future::Future;
use std::time::Duration;

use tokio::sync::mpsc;

// ---------------------------------------------------------------------------
// Timeouts
// ---------------------------------------------------------------------------

/// The work didn't finish within its time limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedOut;

/// Runs `work` for at most `limit`. If the limit passes first, `work` is
/// cancelled and the result is `Err(TimedOut)`.
pub async fn with_timeout<T>(
    limit: Duration,
    _work: impl Future<Output = T>,
) -> Result<T, TimedOut> {
    todo!("run the work for at most {limit:?}")
}

// ---------------------------------------------------------------------------
// Retries
// ---------------------------------------------------------------------------

/// How `retry` spaces out its attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// How many attempts in all, the first one included. At least 1.
    pub attempts: u32,
    /// How long one attempt may take before it counts as failed.
    pub attempt_timeout: Duration,
    /// The wait after the first failed attempt. Each wait after that is twice
    /// the one before, up to `max_backoff`.
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
}

/// Why the last attempt failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryError<E> {
    /// The operation returned this error.
    Failed(E),
    /// The operation took longer than `attempt_timeout`.
    TimedOut,
}

/// Calls `operation` until it succeeds or `policy.attempts` attempts have
/// failed, and returns the first success or the last failure. Each call gets
/// the attempt's number, starting at 1.
pub async fn retry<T, E, F, Fut>(policy: RetryPolicy, _operation: F) -> Result<T, RetryError<E>>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    todo!("try up to {} times", policy.attempts)
}

// ---------------------------------------------------------------------------
// Hedged requests
// ---------------------------------------------------------------------------

/// Starts `primary`, and if it hasn't finished after `delay`, starts `backup`
/// as well. Returns the result of whichever finishes first and cancels the
/// other. `backup` doesn't run at all if `primary` finishes within `delay`.
pub async fn hedged<T>(
    _primary: impl Future<Output = T>,
    _backup: impl Future<Output = T>,
    delay: Duration,
) -> T {
    todo!("race the primary against a backup started after {delay:?}")
}

// ---------------------------------------------------------------------------
// Batching
// ---------------------------------------------------------------------------

/// Reads `items` and passes them on to `batches` in groups, in order. A batch
/// goes out as soon as it holds `max_size` items, or `max_wait` after its
/// first item arrived, whichever comes first. When `items` closes, what's left
/// goes out as a last batch and the function returns. If nobody is receiving
/// batches any more, it returns instead of sending. Batches are never empty.
/// `max_size` is at least 1.
pub async fn batch<T>(
    _items: mpsc::Receiver<T>,
    _batches: mpsc::Sender<Vec<T>>,
    max_size: usize,
    max_wait: Duration,
) {
    todo!("batch up to {max_size} items, waiting at most {max_wait:?}")
}
