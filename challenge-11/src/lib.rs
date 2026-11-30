use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Why a URL produced no page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    NotFound,
    Status(u16),
    Network(String),
    /// The aggregation was cancelled before this URL was fetched.
    Cancelled,
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::NotFound => write!(f, "not found"),
            FetchError::Status(code) => write!(f, "server answered with status {code}"),
            FetchError::Network(message) => write!(f, "network error: {message}"),
            FetchError::Cancelled => write!(f, "cancelled before it was fetched"),
        }
    }
}

impl std::error::Error for FetchError {}

/// Downloads documents. `Sync` because every worker thread shares one fetcher.
pub trait Fetcher: Sync {
    fn fetch(&self, url: &str) -> Result<String, FetchError>;
}

/// What the aggregator extracts from one document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub url: String,
    pub title: Option<String>,
    pub links: Vec<String>,
}

/// Extracts the title and the links from an HTML document.
pub fn process(url: &str, html: &str) -> Page {
    todo!(
        "extract the title and links of {url} from {} bytes of HTML",
        html.len()
    )
}

/// A flag that tells running work to stop. Clones share the same flag.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Fetches and processes many URLs on a fixed number of worker threads.
pub struct Aggregator<F: Fetcher> {
    fetcher: F,
    workers: usize,
}

impl<F: Fetcher> Aggregator<F> {
    pub fn new(fetcher: F, workers: usize) -> Self {
        Self { fetcher, workers }
    }

    /// The fetcher this aggregator uses.
    pub fn fetcher(&self) -> &F {
        &self.fetcher
    }

    /// Fetches and processes every URL and returns one result per URL, in the
    /// same order as `urls`.
    pub fn aggregate(&self, urls: &[&str], cancel: &CancelToken) -> Vec<Result<Page, FetchError>> {
        todo!(
            "fetch {} urls with {} workers until {cancel:?} is cancelled",
            urls.len(),
            self.workers
        )
    }
}
