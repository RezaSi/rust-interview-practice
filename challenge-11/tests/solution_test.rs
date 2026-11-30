use std::collections::{HashMap, HashSet};
use std::sync::{Condvar, Mutex};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use challenge_11::{Aggregator, CancelToken, FetchError, Fetcher, Page, process};

/// A pretend internet that records what happens to it.
#[derive(Default)]
struct FakeWeb {
    pages: HashMap<String, Result<String, FetchError>>,
    calls: Mutex<Calls>,
    changed: Condvar,
    /// Every fetch waits (at most two seconds) until another fetch runs at the
    /// same time. Proves parallelism without relying on timing.
    wait_for_company: bool,
    /// `(slow, fast)`: fetching `slow` waits until `fast` has finished.
    hold: Option<(String, String)>,
    /// Cancels the token when the n-th fetch starts.
    cancel_on: Option<(usize, CancelToken)>,
}

#[derive(Default)]
struct Calls {
    started: Vec<String>,
    finished: Vec<String>,
    threads: HashSet<ThreadId>,
    in_flight: usize,
    max_in_flight: usize,
    met: bool,
}

impl Fetcher for FakeWeb {
    fn fetch(&self, url: &str) -> Result<String, FetchError> {
        let mut calls = self.calls.lock().unwrap();
        calls.started.push(url.to_string());
        calls.threads.insert(thread::current().id());
        calls.in_flight += 1;
        calls.max_in_flight = calls.max_in_flight.max(calls.in_flight);
        if calls.in_flight >= 2 {
            calls.met = true;
        }
        if let Some((n, token)) = &self.cancel_on {
            if calls.started.len() == *n {
                token.cancel();
            }
        }
        self.changed.notify_all();

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let alone = self.wait_for_company && !calls.met;
            let held = matches!(&self.hold, Some((slow, fast)) if slow == url && !calls.finished.contains(fast));
            if !alone && !held {
                break;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                calls.met = true; // stop making later fetches wait
                break;
            }
            calls = self.changed.wait_timeout(calls, left).unwrap().0;
        }

        calls.in_flight -= 1;
        calls.finished.push(url.to_string());
        self.changed.notify_all();
        drop(calls);
        self.pages
            .get(url)
            .cloned()
            .unwrap_or(Err(FetchError::NotFound))
    }
}

fn html(title: &str, links: &[&str]) -> String {
    let anchors: String = links
        .iter()
        .map(|link| format!(r#"<a href="{link}">{link}</a>"#))
        .collect();
    format!("<html><head><title>{title}</title></head><body>{anchors}</body></html>")
}

/// A web where every URL in `urls` serves a page titled "Title of <url>".
fn web(urls: &[&str]) -> FakeWeb {
    let mut web = FakeWeb::default();
    for url in urls {
        web.pages
            .insert(url.to_string(), Ok(html(&format!("Title of {url}"), &[])));
    }
    web
}

fn numbered_urls(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("https://site{i}.dev")).collect()
}

fn as_strs(urls: &[String]) -> Vec<&str> {
    urls.iter().map(String::as_str).collect()
}

fn page_urls(results: &[Result<Page, FetchError>]) -> Vec<String> {
    results
        .iter()
        .map(|r| r.as_ref().expect("expected a page").url.clone())
        .collect()
}

#[test]
fn process_extracts_the_title_and_links() {
    let html = r#"<html><head><title>  Rust Weekly  </title></head>
        <body><a href="https://this-week-in-rust.org">TWiR</a> and <a href="/archive">archive</a></body></html>"#;

    let page = process("https://example.com", html);

    assert_eq!(
        page,
        Page {
            url: "https://example.com".to_string(),
            title: Some("Rust Weekly".to_string()),
            links: vec![
                "https://this-week-in-rust.org".to_string(),
                "/archive".to_string()
            ],
        }
    );
}

#[test]
fn process_without_a_title() {
    assert_eq!(process("u", "<p>no title here</p>").title, None);
    assert_eq!(
        process("u", "<title>   </title>").title,
        None,
        "a blank title counts as missing"
    );
    assert_eq!(
        process("u", "<title>First</title><title>Second</title>")
            .title
            .as_deref(),
        Some("First")
    );
}

#[test]
fn process_keeps_links_in_document_order() {
    let html = r#"<a href="/b">b</a><a href="/a">a</a><a href="/b">b again</a>"#;
    assert_eq!(process("u", html).links, ["/b", "/a", "/b"]);
}

#[test]
fn process_ignores_an_unterminated_link() {
    let html = r#"<a href="/ok">ok</a> <a href="/broken>broken</a>"#;
    assert_eq!(process("u", html).links, ["/ok"]);
}

#[test]
fn aggregates_every_url_in_order() {
    let urls = ["https://a.dev", "https://b.dev", "https://c.dev"];
    let aggregator = Aggregator::new(web(&urls), 2);

    let results = aggregator.aggregate(&urls, &CancelToken::new());

    assert_eq!(page_urls(&results), urls);
    assert_eq!(
        results[1].as_ref().unwrap().title.as_deref(),
        Some("Title of https://b.dev")
    );
}

#[test]
fn results_keep_input_order_when_fetches_finish_out_of_order() {
    let mut fake = web(&["slow", "fast"]);
    fake.hold = Some(("slow".to_string(), "fast".to_string()));
    let aggregator = Aggregator::new(fake, 2);

    let results = aggregator.aggregate(&["slow", "fast"], &CancelToken::new());

    assert_eq!(page_urls(&results), ["slow", "fast"]);
    assert_eq!(
        aggregator.fetcher().calls.lock().unwrap().finished,
        ["fast", "slow"],
        "with two workers, \"fast\" should finish while \"slow\" is still running"
    );
}

#[test]
fn failed_fetches_do_not_stop_the_others() {
    let mut fake = web(&["ok-1", "ok-2"]);
    fake.pages
        .insert("broken".to_string(), Err(FetchError::Status(500)));
    let aggregator = Aggregator::new(fake, 3);

    let results = aggregator.aggregate(&["ok-1", "missing", "broken", "ok-2"], &CancelToken::new());

    assert!(results[0].is_ok());
    assert_eq!(results[1], Err(FetchError::NotFound));
    assert_eq!(results[2], Err(FetchError::Status(500)));
    assert!(results[3].is_ok());
}

#[test]
fn each_distinct_url_is_fetched_once() {
    let aggregator = Aggregator::new(web(&["a", "b"]), 4);

    let results = aggregator.aggregate(
        &["a", "b", "a", "a", "b", "missing", "missing"],
        &CancelToken::new(),
    );

    assert_eq!(results.len(), 7);
    assert_eq!(results[0], results[2]);
    assert_eq!(results[0], results[3]);
    assert_eq!(results[1], results[4]);
    assert_eq!(results[6], Err(FetchError::NotFound));
    let mut started = aggregator.fetcher().calls.lock().unwrap().started.clone();
    started.sort();
    assert_eq!(started, ["a", "b", "missing"]);
}

#[test]
fn fetches_run_in_parallel() {
    let urls = numbered_urls(8);
    let mut fake = web(&as_strs(&urls));
    fake.wait_for_company = true;
    let aggregator = Aggregator::new(fake, 4);

    let results = aggregator.aggregate(&as_strs(&urls), &CancelToken::new());

    assert!(results.iter().all(Result::is_ok));
    assert!(
        aggregator.fetcher().calls.lock().unwrap().max_in_flight >= 2,
        "no two fetches ever ran at the same time with 4 workers"
    );
}

#[test]
fn never_uses_more_threads_than_workers() {
    let urls = numbered_urls(40);
    let aggregator = Aggregator::new(web(&as_strs(&urls)), 3);

    let results = aggregator.aggregate(&as_strs(&urls), &CancelToken::new());

    assert!(results.iter().all(Result::is_ok));
    let calls = aggregator.fetcher().calls.lock().unwrap();
    assert!(
        calls.threads.len() <= 3,
        "{} different threads fetched with 3 workers",
        calls.threads.len()
    );
    assert!(calls.max_in_flight <= 3);
}

#[test]
fn zero_workers_is_treated_as_one() {
    let aggregator = Aggregator::new(web(&["a", "b"]), 0);

    let results = aggregator.aggregate(&["a", "b"], &CancelToken::new());

    assert_eq!(page_urls(&results), ["a", "b"]);
}

#[test]
fn no_urls_means_no_fetches() {
    let aggregator = Aggregator::new(web(&["a"]), 4);

    assert!(aggregator.aggregate(&[], &CancelToken::new()).is_empty());
    assert!(
        aggregator
            .fetcher()
            .calls
            .lock()
            .unwrap()
            .started
            .is_empty()
    );
}

#[test]
fn cancelled_before_starting() {
    let token = CancelToken::new();
    token.cancel();
    let aggregator = Aggregator::new(web(&["a", "b", "c"]), 2);

    let results = aggregator.aggregate(&["a", "b", "c"], &token);

    assert_eq!(results, vec![Err(FetchError::Cancelled); 3]);
    assert!(
        aggregator
            .fetcher()
            .calls
            .lock()
            .unwrap()
            .started
            .is_empty()
    );
}

#[test]
fn cancelling_stops_new_fetches() {
    let token = CancelToken::new();
    let urls = numbered_urls(10);
    let mut fake = web(&as_strs(&urls));
    fake.cancel_on = Some((3, token.clone()));
    let aggregator = Aggregator::new(fake, 1);

    let results = aggregator.aggregate(&as_strs(&urls), &token);

    assert_eq!(aggregator.fetcher().calls.lock().unwrap().started.len(), 3);
    assert!(
        results[..3].iter().all(Result::is_ok),
        "fetches that already started keep their results"
    );
    assert!(
        results[3..]
            .iter()
            .all(|r| *r == Err(FetchError::Cancelled))
    );
}

#[test]
fn large_batch_with_duplicates_and_failures() {
    let urls = numbered_urls(150);
    let mut fake = web(&as_strs(&urls));
    for url in urls.iter().step_by(7) {
        fake.pages.insert(
            url.clone(),
            Err(FetchError::Network("connection reset".to_string())),
        );
    }
    let mut requested = as_strs(&urls);
    requested.extend(as_strs(&urls[..50]));
    let aggregator = Aggregator::new(fake, 8);

    let results = aggregator.aggregate(&requested, &CancelToken::new());

    assert_eq!(results.len(), 200);
    for (i, (url, result)) in requested.iter().zip(&results).enumerate() {
        let failing = (i % 150) % 7 == 0;
        match result {
            Ok(page) => assert!(!failing && page.url == *url, "unexpected page at {i}"),
            Err(error) => assert!(failing, "unexpected error at {i}: {error}"),
        }
    }
    assert_eq!(
        aggregator.fetcher().calls.lock().unwrap().started.len(),
        150
    );
}
