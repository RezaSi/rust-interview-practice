use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// A failed fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchError {
    pub url: String,
    pub reason: String,
}

/// Something that fetches URLs. The tests use fakes that take a set amount
/// of time and then succeed or fail.
pub trait Fetcher: Send + Sync + 'static {
    fn fetch(&self, url: &str) -> impl Future<Output = Result<String, FetchError>> + Send;
}

/// Blocking work, to run off the async runtime's threads.
pub type BlockingJob<T> = Box<dyn FnOnce() -> T + Send>;

/// Async work, to run as a task of its own.
pub type Job<T> = Pin<Box<dyn Future<Output = T> + Send>>;

/// Fetches every URL at the same time, each in a task of its own, and returns
/// the results in the order of `urls`.
pub async fn fetch_all<F: Fetcher>(
    _fetcher: Arc<F>,
    urls: Vec<String>,
) -> Vec<Result<String, FetchError>> {
    todo!("fetch {} URLs at the same time", urls.len())
}

/// Starts every fetch at once and returns the body of the first one to
/// succeed, as soon as it arrives. The fetches still running are cancelled.
/// `None` if none of them succeeds.
pub async fn fetch_first<F: Fetcher>(_fetcher: Arc<F>, urls: Vec<String>) -> Option<String> {
    todo!("race {} fetches", urls.len())
}

/// Runs blocking jobs (CPU-heavy work, blocking I/O) all at once, without
/// blocking the async runtime, and returns their results in order.
pub async fn run_blocking<T: Send + 'static>(jobs: Vec<BlockingJob<T>>) -> Vec<T> {
    todo!("run {} blocking jobs", jobs.len())
}

/// Runs each job as a task of its own, so that one that panics doesn't take
/// the others down. Returns each job's output, or the message it panicked
/// with, in order.
pub async fn run_isolated<T: Send + 'static>(jobs: Vec<Job<T>>) -> Vec<Result<T, String>> {
    todo!("run {} jobs in tasks of their own", jobs.len())
}
