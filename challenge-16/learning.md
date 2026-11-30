# Learning Materials for Performance Optimization

## Measure, Then Change

Guessing where time goes is usually wrong. Before optimizing real code:

1. **Build in release mode.** `cargo test` and `cargo run` use debug builds by default: no inlining, overflow checks on, often 10 to 50 times slower. Performance numbers from a debug build tell you very little.
2. **Benchmark.** [criterion](https://docs.rs/criterion) and [divan](https://docs.rs/divan) run a function many times and report statistics. Wrap inputs in `std::hint::black_box` so the compiler can't precompute the result.
3. **Profile.** `cargo flamegraph`, `samply`, `perf` on Linux and Instruments on macOS show where the time actually goes.

```rust
// benches/concat.rs, with criterion
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    let parts = ["alpha", "beta", "gamma"];
    c.bench_function("fast_concat", |b| b.iter(|| fast_concat(black_box(&parts), black_box(1_000))));
}

criterion_group!(benches, bench);
criterion_main!(benches);
```

## Complexity First

No micro-optimization rescues the wrong algorithm. Bubble sort on 200,000 numbers is about 40 billion comparisons; `sort_unstable` needs about 3.5 million. Recursive Fibonacci recomputes the same values exponentially often; a loop computes each once. Looking for an item in a `Vec` is O(n), in a `HashSet` O(1) on average. In this challenge every slow function loses to the fast one by orders of magnitude, not percentages, and that's typical of real-world wins too.

## Allocations

A heap allocation is a call into the allocator, often a lock, and later a free. In a tight loop they add up, and growing a buffer piece by piece also copies it each time it reallocates. Ways to avoid them:

```rust
let mut s = String::with_capacity(expected_len); // one allocation up front
let mut v = Vec::with_capacity(n);
v.reserve(more);                                  // make room before a known batch

buffer.clear();                                   // reuse a buffer across loop iterations:
                                                  // keeps its capacity, no new allocation
```

`format!` always creates a new `String`. Inside a loop, prefer `push_str`, or `write!` into an existing `String` (with `use std::fmt::Write`).

## Borrowing Instead of Copying

The cheapest copy is the one you don't make. Returning slices of the input, as `fast_find_all` and `fast_unique_words` do, costs nothing:

```rust
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}
```

The lifetime in `fn fast_find_all<'a>(text: &'a str, ...) -> Vec<(usize, &'a str)>` says the returned slices point into `text`, so the compiler makes sure `text` outlives them. Many iterator adaptors (`split`, `split_whitespace`, `windows`, `chunks`) yield borrowed slices and never allocate. When a function sometimes needs to modify its input and sometimes doesn't, `Cow<str>` returns either a borrow or an owned copy, allocating only when necessary.

## Hashing

`HashMap` and `HashSet` use SipHash by default, which resists hash-flooding attacks from untrusted input. When keys aren't attacker-controlled and hashing shows up in a profile, a faster hasher like [`rustc-hash`](https://docs.rs/rustc-hash) (FxHash) or [`ahash`](https://docs.rs/ahash) can help noticeably.

## How the Tests Count Allocations

The test file installs its own global allocator, a thin wrapper around the system allocator that bumps a thread-local counter:

```rust
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;
```

A `#[global_allocator]` in a test file applies to the whole test binary, your library code included. That makes "how many allocations does this call make" a deterministic, testable number. The same trick (or crates like [`dhat`](https://docs.rs/dhat)) is useful in real projects for keeping hot paths allocation-free.

## Coming from Go

If you solved this challenge in the Go track:

- **Benchmarks:** Go has `testing.B` and `-benchmem` built in. Rust uses crates (criterion, divan) for benchmarking, and a counting allocator or `dhat` plays the role of `-benchmem`.
- **Builders:** `strings.Builder` with `Grow(n)` is `String::with_capacity(n)` with `push_str`.
- **Heap or stack:** Go's escape analysis decides where values live. In Rust it's visible in the types: `String`, `Vec` and `Box` own heap memory, everything else stays where you put it.
- **Substrings:** taking a substring is cheap in both languages (Go strings share memory too), but Go's `strings.ToLower` and Rust's `to_lowercase` both copy the whole string.
- **Garbage collection:** a Go allocation costs at allocation time and again at GC time. Rust frees memory when its owner goes out of scope, so there are no GC pauses, but allocations still cost and are worth reducing in hot paths.

## Further Reading

- [The Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [`String::with_capacity`](https://doc.rust-lang.org/std/string/struct.String.html#method.with_capacity) and [`Vec::with_capacity`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.with_capacity)
- [`std::alloc::GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html)
- [criterion](https://docs.rs/criterion) and [divan](https://docs.rs/divan)
