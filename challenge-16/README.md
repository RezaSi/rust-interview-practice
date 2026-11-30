[View the Scoreboard](SCOREBOARD.md)

# Challenge 16: Performance Optimization

## Problem Statement

The starter code contains five functions that give the right answers slowly. For each `slow_` function, write the `fast_` version: identical results, far less work. The slow versions stay as they are; the tests use them as the reference.

| Slow version | What's wasteful |
|--------------|-----------------|
| `slow_sort` | bubble sort, O(n²) |
| `slow_concat` | builds a brand-new `String` for every piece it appends |
| `slow_fib_sum` | recomputes every Fibonacci number recursively, exponential time |
| `slow_find_all` | lowercases copies of the input and allocates a `String` per position |
| `slow_unique_words` | checks each word against a `Vec` of every word seen so far, O(n²) |

The Go version of this challenge measures with `testing.B` benchmarks. Timing-based tests are flaky, so these tests check things that don't depend on how fast the machine is: the result must match the slow version, a counting allocator checks *how many allocations* a call makes, and generous time limits catch only the wrong complexity class (a few seconds for work that should take milliseconds).

## Function Signatures

```rust
pub fn fast_sort(data: &[i32]) -> Vec<i32>
pub fn fast_concat(parts: &[&str], repeat: usize) -> String
pub fn fast_fib_sum(n: u32) -> u64
pub fn fast_find_all<'a>(text: &'a str, pattern: &str) -> Vec<(usize, &'a str)>
pub fn fast_unique_words(text: &str) -> Vec<&str>
```

## Requirements

1. **`fast_sort`** returns the numbers in ascending order, without changing `data`. It has to sort 200,000 numbers within the time limit.
2. **`fast_concat`** returns `parts` concatenated, repeated `repeat` times, with **at most one allocation**.
3. **`fast_fib_sum`** returns F(1) + F(2) + ... + F(n), where F(1) = F(2) = 1 (and 0 for `n = 0`). It has to handle `n = 90`, whose answer, 7,540,113,804,746,346,428, still fits in a `u64`.
4. **`fast_find_all`** returns every byte position where `pattern` occurs in `text`, ignoring ASCII case and including overlapping matches (`"aa"` occurs in `"aaaa"` at 0, 1 and 2), each with the matching part of the text. The returned `&str`s must be slices of `text`, not new strings, and the call may make **at most one allocation** (the result vector). An empty pattern matches nothing. Text and pattern are ASCII.
5. **`fast_unique_words`** returns the distinct whitespace-separated words in order of first appearance, as slices of `text`. Comparisons are case-sensitive. It has to handle 100,000 words within the time limit.

## Examples

```rust
fast_sort(&[5, 2, 9, 1]);                  // [1, 2, 5, 9]
fast_concat(&["ab", "cd"], 3);             // "abcdabcdabcd"
fast_fib_sum(10);                          // 143
fast_find_all("Rust and rust", "RUST");    // [(0, "Rust"), (9, "rust")]
fast_unique_words("to be or not to be");   // ["to", "be", "or", "not"]
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 16` from the repository root. It copies the starter code to `challenge-16/submissions/<your-username>/solution.rs`.
- **Implement** the five `fast_` functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-16/submissions/<your-username>
cargo test
```

Or from the `challenge-16/` directory:

```bash
./run_tests.sh <your-username>
```

Tests run in debug builds. If you want to see the difference in speed for yourself, write a small benchmark and run it with `cargo bench` or in a `--release` build; see the learning material.
