[View the Scoreboard](SCOREBOARD.md)

# Challenge 11: Concurrent Web Content Aggregator

## Problem Statement

Build the core of a crawler: given a list of URLs, fetch them on a fixed number of worker threads, extract each page's title and links, and return one result per URL, in the order the URLs were given.

The parts are the same as in the Go version, built with the standard library:

- **Worker pool:** at most `workers` fetches run at the same time.
- **Fan-out, fan-in:** URLs are handed out to the workers, and the results are put back in input order no matter which fetch finishes first.
- **Errors per URL:** a failed fetch is reported in that URL's slot and doesn't stop the rest.
- **Cancellation:** a `CancelToken` (a shared flag, already written for you) tells the workers to stop starting new fetches.

Fetching goes through a `Fetcher` trait, so the tests can use a fake web instead of the network. Rate limiting, the other half of the Go challenge, has its own challenge: [challenge 29](../challenge-29).

## Types and Function Signatures

```rust
pub enum FetchError {
    NotFound,
    Status(u16),
    Network(String),
    Cancelled,          // never fetched because the token was cancelled
}

pub trait Fetcher: Sync {
    fn fetch(&self, url: &str) -> Result<String, FetchError>;
}

pub struct Page {
    pub url: String,
    pub title: Option<String>,
    pub links: Vec<String>,
}

pub fn process(url: &str, html: &str) -> Page

pub struct CancelToken { /* provided: new(), cancel(), is_cancelled() */ }

pub struct Aggregator<F: Fetcher> { /* fetcher, workers */ }

impl<F: Fetcher> Aggregator<F> {
    pub fn new(fetcher: F, workers: usize) -> Self      // provided
    pub fn fetcher(&self) -> &F                         // provided
    pub fn aggregate(&self, urls: &[&str], cancel: &CancelToken) -> Vec<Result<Page, FetchError>>
}
```

## Requirements

**Processing** (`process`)

1. `title` is the text between the first `<title>` and the `</title>` after it, with surrounding whitespace trimmed. A missing or blank title is `None`.
2. `links` holds the value of every `href="..."` in the document, in order, duplicates included. An `href="` without a closing quote is ignored. Tags are lowercase; you don't need a real HTML parser.

**Aggregating** (`aggregate`)

3. The result has one entry per URL in `urls`, in the same order. A successful fetch is processed into a `Page`; a failed one keeps the fetcher's error.
4. Each distinct URL is fetched once. Repeated URLs get a copy of the same result.
5. At most `workers` fetches run at once, on at most `workers` threads. With more than one worker, fetches must actually overlap. `workers == 0` is treated as `1`.
6. Once the token is cancelled, no new fetch starts. Fetches already running finish and keep their results; every URL that wasn't fetched gets `Err(FetchError::Cancelled)`. A token that's cancelled before `aggregate` is called means nothing is fetched.

## Example

```rust
let aggregator = Aggregator::new(HttpFetcher::new(), 4);
let cancel = CancelToken::new();

let results = aggregator.aggregate(
    &["https://www.rust-lang.org", "https://example.com/missing"],
    &cancel,
);

// results[0] == Ok(Page { url: "https://www.rust-lang.org", title: Some("Rust Programming Language"), links: [...] })
// results[1] == Err(FetchError::NotFound)
```

(`HttpFetcher` stands for any type implementing `Fetcher`; the tests use an in-memory one.)

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 11` from the repository root. It copies the starter code to `challenge-11/submissions/<your-username>/solution.rs`.
- **Implement** `process` and `Aggregator::aggregate`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-11/submissions/<your-username>
cargo test
```

Or from the `challenge-11/` directory:

```bash
./run_tests.sh <your-username>
```
