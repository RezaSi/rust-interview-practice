use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use challenge_16::{
    fast_concat, fast_fib_sum, fast_find_all, fast_sort, fast_unique_words, slow_concat,
    slow_fib_sum, slow_find_all, slow_sort, slow_unique_words,
};

// Counts heap allocations made by the current thread. Tests run on several
// threads at once, so the counter is thread-local.
thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct CountingAllocator;

// SAFETY: every call is forwarded unchanged to the system allocator; the only
// extra work is bumping a thread-local counter, which doesn't allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// Runs `f` and returns its result with the number of allocations it made.
fn count_allocations<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = ALLOCATIONS.with(Cell::get);
    let result = f();
    let after = ALLOCATIONS.with(Cell::get);
    (result, after - before)
}

/// Runs `f` on another thread and fails if it takes longer than `seconds`.
/// The limits are generous: they only catch the wrong complexity class.
fn finishes_within<T: Send + 'static>(seconds: u64, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    match rx.recv_timeout(Duration::from_secs(seconds)) {
        Ok(value) => value,
        Err(RecvTimeoutError::Timeout) => panic!("took longer than {seconds}s"),
        Err(RecvTimeoutError::Disconnected) => panic!("the function panicked"),
    }
}

/// A small deterministic pseudo-random generator (xorshift), so the inputs are
/// the same on every run.
fn numbers(count: usize, seed: u64) -> Vec<i32> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % 2_001) as i32 - 1_000
        })
        .collect()
}

#[test]
fn fast_sort_matches_slow_sort() {
    let inputs = [
        vec![],
        vec![1],
        vec![5, 2, 9, 1, 5, 6],
        vec![3, 3, 3, -3, 0],
        (1..=50).collect(),
        (1..=50).rev().collect(),
        numbers(500, 42),
    ];
    for input in inputs {
        assert_eq!(fast_sort(&input), slow_sort(&input), "sorting {input:?}");
    }
}

#[test]
fn fast_sort_is_fast() {
    let input = numbers(200_000, 7);

    let sorted = finishes_within(5, move || fast_sort(&input));

    assert_eq!(sorted.len(), 200_000);
    assert!(
        sorted.windows(2).all(|pair| pair[0] <= pair[1]),
        "not sorted"
    );
}

#[test]
fn fast_concat_matches_slow_concat() {
    let cases: [(&[&str], usize); 5] = [
        (&["ab", "cd"], 3),
        (&["Rust"], 1),
        (&["x", "", "yz"], 4),
        (&["never"], 0),
        (&[], 10),
    ];
    for (parts, repeat) in cases {
        assert_eq!(fast_concat(parts, repeat), slow_concat(parts, repeat));
    }
    assert_eq!(fast_concat(&["🦀", "é"], 2), "🦀é🦀é");
}

#[test]
fn fast_concat_allocates_once() {
    let parts = ["alpha", "beta", "gamma", "delta"];

    let (result, allocations) = count_allocations(|| fast_concat(&parts, 1_000));

    assert_eq!(result.len(), 19 * 1_000);
    assert!(
        allocations <= 1,
        "{allocations} allocations: work out the final length first and allocate once"
    );
}

#[test]
fn fast_fib_sum_matches_slow_fib_sum() {
    for n in 0..=25 {
        assert_eq!(fast_fib_sum(n), slow_fib_sum(n), "n = {n}");
    }
    assert_eq!(fast_fib_sum(25), 196_417);
}

#[test]
fn fast_fib_sum_handles_large_n() {
    let sum = finishes_within(2, || fast_fib_sum(90));
    assert_eq!(sum, 7_540_113_804_746_346_428);
}

#[test]
fn fast_find_all_matches_slow_find_all() {
    let cases = [
        ("The rust in Rust is RUST", "rust"),
        ("aaaa", "aa"),
        ("no match here", "xyz"),
        ("short", "much longer pattern"),
        ("Case CASE case cAsE", "case"),
        ("anything", ""),
    ];
    for (text, pattern) in cases {
        let fast: Vec<(usize, String)> = fast_find_all(text, pattern)
            .into_iter()
            .map(|(position, found)| (position, found.to_string()))
            .collect();
        assert_eq!(
            fast,
            slow_find_all(text, pattern),
            "searching {pattern:?} in {text:?}"
        );
    }
}

#[test]
fn fast_find_all_returns_slices_of_the_text() {
    let text = String::from("Ferris likes rust. RUST likes Ferris.");

    let found = fast_find_all(&text, "rust");

    assert_eq!(found, [(13, "rust"), (19, "RUST")]);
    let text_range = text.as_bytes().as_ptr_range();
    for (_, slice) in &found {
        assert!(
            text_range.contains(&slice.as_ptr()),
            "return slices of `text` instead of new strings"
        );
    }
}

#[test]
fn fast_find_all_allocates_at_most_once() {
    let text = "one fish, two fish, red fish, blue fish";

    let (found, allocations) = count_allocations(|| fast_find_all(text, "FISH"));

    assert_eq!(found.len(), 4);
    assert!(
        allocations <= 1,
        "{allocations} allocations: the result vector should be the only one"
    );
}

#[test]
fn fast_unique_words_matches_slow_unique_words() {
    for text in [
        "the quick brown fox jumps over the lazy dog the end",
        "",
        "   spaced    out   ",
        "a A a A",
        "repeat repeat repeat",
    ] {
        let fast: Vec<String> = fast_unique_words(text)
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(fast, slow_unique_words(text), "words of {text:?}");
    }
}

#[test]
fn fast_unique_words_is_fast() {
    let text: String = (0..100_000)
        .map(|i| format!("word{} ", i % 50_000))
        .collect();

    let unique = finishes_within(5, move || fast_unique_words(&text).len());

    assert_eq!(unique, 50_000);
}
