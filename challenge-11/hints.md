# Hints for Concurrent Web Content Aggregator

## Hint 1: Parsing with `find` and Slices
`str::find` returns the byte index of a substring. Find `"<title>"`, skip past it, find `"</title>"` in the rest, and slice between them. Byte indexes from `find` always land on character boundaries, so the slicing can't panic. `?` on the `Option`s gives you an early `None` when a tag is missing.

## Hint 2: Walking Through the Links
Keep a `rest: &str` that you shrink as you go: find `href="`, move `rest` past it, find the closing `"`, push the slice in between, move `rest` past the quote, repeat. When there's no closing quote, stop.

## Hint 3: Fetch Each URL Once
Before starting threads, build the list of distinct URLs in first-seen order, plus a `HashMap<&str, usize>` from each URL to its index in that list. The workers only see the distinct list; at the end you look up every original URL's result by index.

## Hint 4: Handing Out Work
Share an `AtomicUsize` between the workers. Each one loops: check the cancel token, claim an index with `fetch_add(1, Ordering::Relaxed)`, stop if the index is past the end, fetch and process. Checking the token *before* claiming each URL is what makes cancellation stop new work while letting running fetches finish.

## Hint 5: Results Go Back by Index
Each worker returns a `Vec<(usize, Result<Page, FetchError>)>` from its closure. After joining, write each result into a `Vec<Option<...>>` at its index. Anything still `None` was never fetched, so it becomes `Err(FetchError::Cancelled)`. Pushing results in the order they arrive would give you completion order, not input order.

## Hint 6: Borrowing Inside Threads
`std::thread::scope` lets the workers borrow `self`, the URL list and the atomic counter directly. No `Arc` or cloning needed. Spawn `workers.max(1).min(number_of_urls)` threads, so nobody spawns threads with nothing to do.
