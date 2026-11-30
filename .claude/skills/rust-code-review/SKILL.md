---
name: rust-code-review
description: Review Rust code the way an experienced Rust developer would, covering correctness, ownership, error handling, API design, concurrency, async and performance, with concrete fixes. Use when asked to review a challenge solution, a diff, or any Rust file, or before submitting a solution.
---

# Reviewing Rust code

Review for the person who wrote the code: tell them what matters most, show the fix, and explain the reason so they can apply it next time. A review that lists forty nits teaches nothing.

## Before reading the code

1. Run what the toolchain can tell you for free:
   - `cargo build` and `cargo test` (in a challenge: from the submission folder)
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo fmt --check`
   - optionally `cargo clippy -- -W clippy::pedantic` for ideas, but treat those as suggestions, never as must-fix
2. If it's a challenge solution, read the challenge `README.md` and the test names so you review against the actual requirements.

## What to look at, in priority order

### 1. Correctness

- Edge cases: empty input, one element, duplicates, `i32::MAX`/`MIN`, non-ASCII strings (`len()` is bytes, indexing a `str` panics on non-char boundaries), zero and negative sizes.
- Integer overflow: fine to panic in debug, but say whether `checked_`/`saturating_`/`wrapping_` was the intended behavior.
- Panics in library code: `unwrap()`, `expect()`, slice indexing, division by zero, `RefCell` double borrows. Each should be either impossible (say why in a comment or `expect` message) or turned into a `Result`/`Option`.
- Floating point: equality comparisons, accumulated rounding; money in floats.

### 2. Ownership and borrowing

- Parameters: `&str` over `&String`, `&[T]` over `&Vec<T>`, `impl AsRef<str>`/`impl IntoIterator<Item = T>` when it helps callers. Take ownership (`String`, `Vec<T>`) only when the function stores or consumes it.
- Clones: every `.clone()` should be deliberate. Common unnecessary ones: cloning to satisfy the borrow checker when a shorter borrow would do, cloning a `String` to compare it, `iter().cloned().collect()` just to iterate again.
- Returning references from queries (`Option<&T>`) instead of copies, when the caller doesn't need ownership.
- `Rc<RefCell<_>>` or `Arc<Mutex<_>>` used to avoid thinking about ownership; often a different data layout (indices, an arena, passing `&mut` down) is simpler.
- Lifetimes on structs: fine when the struct is a short-lived view; a smell when it's long-lived application state.

### 3. Error handling

- Library code returns `Result<T, E>` with a specific error type: an enum implementing `Display` and `std::error::Error`, with data in its variants. `String` errors and `Box<dyn Error>` are fine in binaries and tests, not in a library API.
- `?` instead of manual `match`/`unwrap` chains; `impl From<SourceError> for MyError` (or `thiserror`'s `#[from]`) to make `?` work across layers.
- Underlying causes preserved through `source()`, not flattened into a message.
- Errors that can't happen modeled as types instead (an enum state machine, a `NonZeroU32`, a newtype that validates on construction).

### 4. API design

- Names: `snake_case` functions, `CamelCase` types, `is_`/`has_` for predicates, `try_` for fallible variants, `into_`/`as_`/`to_` conversion conventions.
- Derive the common traits users expect: `Debug` always, `Clone`, `PartialEq`, `Eq`, `Hash`, `Default` when they make sense.
- `#[must_use]` on functions whose result is the whole point (pure computations, builders).
- Many optional parameters: a builder or an options struct with `Default`, not five `Option` arguments.
- Newtypes for ids, money and units, so a `UserId` can't be passed where an `OrderId` is expected.
- `pub` only what callers need.

### 5. Idioms

- Iterators over index loops: `iter().enumerate()`, `zip`, `windows`, `chunks`, `filter_map`, `fold`, `sum`, `max_by_key`, `position`, `any`/`all`.
- The `entry` API for maps instead of `contains_key` + `insert` + `get_mut`.
- `let ... else`, `if let`, `matches!`, `Option::map_or`, `unwrap_or_default`, `then_some`.
- `match` on enums with every variant handled explicitly instead of a catch-all `_` that hides new variants.
- `impl Display` instead of a `to_string` method; `impl FromStr` for parsing; `From`/`TryFrom` for conversions.
- Constants and statics: `const` for values, `std::sync::LazyLock` for things computed once (a compiled `Regex`).

### 6. Concurrency (threads)

- Data races are impossible in safe Rust, deadlocks aren't. Check lock ordering whenever two locks are held at once.
- Lock scope: guards held longer than needed, or held while calling user callbacks or doing I/O.
- `std::thread::scope` when threads borrow local data, instead of `Arc`-wrapping everything.
- Channels: who closes them (dropping the last `Sender`) and whether receivers can hang forever.
- Atomics: `Relaxed` is fine for counters and statistics; anything that publishes data to another thread needs `Acquire`/`Release` or a lock.

### 7. Async (tokio and friends)

- Blocking inside async code: `std::thread::sleep`, `std::fs`, CPU-heavy loops, `std::sync::Mutex` held across `.await`. Use `tokio::time::sleep`, `tokio::fs`, `spawn_blocking`, or `tokio::sync::Mutex` when a lock really must live across an await.
- Spawned tasks nobody awaits or aborts; errors inside them silently lost. `JoinSet` collects them.
- Unbounded channels where backpressure matters.
- `select!` branches that aren't cancellation safe (partially read data lost when another branch wins).
- Timeouts on anything that talks to the network.

### 8. Performance

Only after the above, and only where it matters:

- Algorithmic complexity first: nested loops over the same data, repeated linear searches that should be a `HashMap`/`HashSet`, sorting inside a loop.
- Allocation: `Vec::with_capacity`/`String::with_capacity` when the size is known, `push_str`/`write!` instead of repeated `format!`, reusing buffers in loops, `&str` slices instead of new `String`s.
- `sort_unstable` when stability doesn't matter; `BinaryHeap` for top-k; `VecDeque` for queues.
- Don't recommend `unsafe` for speed in review comments. If it's already there, every block needs a `// SAFETY:` comment explaining why the invariants hold.

### 9. Tests and readability

- Missing cases you noticed while reviewing: suggest the exact test.
- Comments that explain *why*; delete comments that repeat the code.
- Long functions that do three things: suggest the split.

## How to write the review

```
Summary: one or two sentences on the overall state.

Must fix
- file.rs:42  What's wrong, why it matters, and the fix (with a short code snippet).

Worth changing
- ...

Nice to have
- ...

What's good
- One or two specific things done well.
```

- Point to lines. Show the replacement code, not just a description.
- Separate "this is a bug" from "I'd write it differently". Don't present taste as a rule.
- In a learning context (a challenge solution), cap it at the five most useful points and say which one to fix first.
- If the code is good, say so plainly and keep the review short.
